#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <mmsystem.h>
#include <d3d11.h>
#include <d3dcompiler.h>
#include <dxgi1_2.h>
#include <wrl/client.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <share.h>

using Microsoft::WRL::ComPtr;

static void check(HRESULT result, const char* step) {
    if (FAILED(result)) {
        std::fprintf(stderr, "%s failed (0x%08lx)\n", step, result);
        std::exit(1);
    }
}

static long long ticks() {
    LARGE_INTEGER value;
    QueryPerformanceCounter(&value);
    return value.QuadPart;
}

static LRESULT CALLBACK window_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY) PostQuitMessage(0);
    return DefWindowProcW(hwnd, msg, wp, lp);
}

static constexpr char shader[] = R"(
cbuffer Frame : register(b0) { uint index; float fps; float2 size; };
float4 vs(uint id : SV_VertexID) : SV_Position {
    float2 p = float2((id << 1) & 2, id & 2);
    return float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1);
}
float4 ps(float4 position : SV_Position) : SV_Target {
    float2 p = position.xy * float2(1920, 1080) / size;
    float seconds = index / fps;
    uint scene = (uint)(seconds / 4) % 4;
    float phase = frac(seconds / 4);
    float pan = (1 - abs(2 * phase - 1)) * (scene == 0 ? 480 : 1350);
    float2 q = p + float2(scene == 2 ? -pan : pan, scene == 3 ? pan * .22 : 0);
    float tiles = fmod(floor(q.x / 37) + floor(q.y / 29), 2);
    float3 rgb = lerp(float3(.14,.25,.29), float3(.29,.37,.43), tiles);
    rgb += .08 * sin(q.x * .012 + q.y * .019);
    rgb *= lerp(.72, 1.18, position.y / size.y);
    if (fmod(q.x + 2000, 213) < 3 || fmod(q.y, 159) < 2) rgb = float3(.67,.8,.82);
    float2 actor = p - float2(180 + 1550 * phase, 475 + 130 * sin(seconds * 2));
    if (abs(actor.x) < 32 && abs(actor.y) < 97) rgb = float3(.85,.26,.07);
    if (abs(actor.x + .18 * actor.y) < 2 && abs(actor.y) < 190) rgb = float3(.99,.88,.41);
    if (length(max(abs(p - float2(960, 81)) - float2(194, 22), 0)) < 18) {
        rgb = lerp(rgb, float3(.12,.14,.18), .57);
        float2 hud = p - float2(800, 81);
        if (length(hud) < 13 || (abs(hud.y) < 5 && hud.x > 32 && hud.x < 293 &&
            fmod(hud.x,22) < 16)) rgb = lerp(rgb, float3(.92,.96,1), .78);
    }
    if (abs(p.x - 960) < 1 || abs(p.y - 540) < 1) {
        if (length(p - float2(960,540)) < 13) rgb = float3(.94,.97,1);
    }
    if (p.x >= 36 && p.x < 336 && p.y >= 1013 && p.y < 1053) {
        uint digit = min(23, (uint)((p.x - 36) / 12));
        uint bits = (0xA5 << 16) | (index & 0xFFFF);
        rgb = ((bits >> (23 - digit)) & 1) ? .94 : .04;
    }
    return float4(rgb, 1);
}
)";

static ComPtr<ID3DBlob> compile(const char* entry, const char* profile) {
    ComPtr<ID3DBlob> code, errors;
    const HRESULT result = D3DCompile(shader, std::strlen(shader), "fixture", nullptr,
        nullptr, entry, profile, D3DCOMPILE_WARNINGS_ARE_ERRORS | D3DCOMPILE_OPTIMIZATION_LEVEL3,
        0, &code, &errors);
    if (errors) std::fputs(static_cast<const char*>(errors->GetBufferPointer()), stderr);
    check(result, entry);
    return code;
}

int main(int argc, char** argv) {
    if ((argc != 3 && argc != 5) || (std::strcmp(argv[1], "24") && std::strcmp(argv[1], "30") &&
        std::strcmp(argv[1], "60") && std::strcmp(argv[1], "71"))) {
        std::fputs("usage: fg-fixture.exe <24|30|60|71> <frames.csv> [width height]\n", stderr);
        return 2;
    }
    const int fps = std::atoi(argv[1]);
    FILE* csv = _fsopen(argv[2], "w", _SH_DENYWR);
    if (!csv) return 2;
    std::setvbuf(csv, nullptr, _IOLBF, 4096);
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    const HINSTANCE instance = GetModuleHandleW(nullptr);
    WNDCLASSW cls{};
    cls.hInstance = instance;
    cls.lpfnWndProc = window_proc;
    cls.lpszClassName = L"FlowScaleFGFixture";
    if (!RegisterClassW(&cls)) return 1;
    const UINT width = argc == 5 ? static_cast<UINT>(std::atoi(argv[3])) : GetSystemMetrics(SM_CXSCREEN);
    const UINT height = argc == 5 ? static_cast<UINT>(std::atoi(argv[4])) : GetSystemMetrics(SM_CYSCREEN);
    if (!width || !height || width > 8192 || height > 8192) return 2;
    const HWND hwnd = CreateWindowW(cls.lpszClassName, L"FlowScale FG Benchmark Fixture",
        WS_POPUP, 0, 0, width, height, nullptr, nullptr, instance, nullptr);
    if (!hwnd) return 1;

    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    check(D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, nullptr, 0,
        D3D11_SDK_VERSION, &device, nullptr, &context), "D3D11CreateDevice");
    ComPtr<IDXGIDevice> dxgi;
    ComPtr<IDXGIAdapter> adapter;
    ComPtr<IDXGIFactory2> factory;
    check(device.As(&dxgi), "IDXGIDevice");
    check(dxgi->GetAdapter(&adapter), "GetAdapter");
    check(adapter->GetParent(IID_PPV_ARGS(&factory)), "GetParent");
    DXGI_ADAPTER_DESC adapter_desc{};
    check(adapter->GetDesc(&adapter_desc), "GetAdapterDesc");
    DXGI_SWAP_CHAIN_DESC1 desc{};
    desc.Width = width;
    desc.Height = height;
    desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    desc.SampleDesc.Count = 1;
    desc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    desc.BufferCount = 2;
    desc.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;
    ComPtr<IDXGISwapChain1> swapchain;
    check(factory->CreateSwapChainForHwnd(device.Get(), hwnd, &desc, nullptr, nullptr,
        &swapchain), "CreateSwapChainForHwnd");
    check(factory->MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER), "MakeWindowAssociation");
    ComPtr<ID3D11Texture2D> back_buffer;
    ComPtr<ID3D11RenderTargetView> target;
    check(swapchain->GetBuffer(0, IID_PPV_ARGS(&back_buffer)), "GetBuffer");
    check(device->CreateRenderTargetView(back_buffer.Get(), nullptr, &target), "CreateRTV");

    const auto vs_code = compile("vs", "vs_5_0");
    const auto ps_code = compile("ps", "ps_5_0");
    ComPtr<ID3D11VertexShader> vs;
    ComPtr<ID3D11PixelShader> ps;
    check(device->CreateVertexShader(vs_code->GetBufferPointer(), vs_code->GetBufferSize(),
        nullptr, &vs), "CreateVertexShader");
    check(device->CreatePixelShader(ps_code->GetBufferPointer(), ps_code->GetBufferSize(),
        nullptr, &ps), "CreatePixelShader");
    struct Frame { unsigned index; float fps, width, height; };
    Frame frame{0, static_cast<float>(fps), static_cast<float>(width), static_cast<float>(height)};
    const D3D11_BUFFER_DESC constants{sizeof(Frame), D3D11_USAGE_DEFAULT,
        D3D11_BIND_CONSTANT_BUFFER, 0, 0, 0};
    ComPtr<ID3D11Buffer> buffer;
    check(device->CreateBuffer(&constants, nullptr, &buffer), "CreateBuffer");
    const D3D11_VIEWPORT viewport{0, 0, frame.width, frame.height, 0, 1};
    context->RSSetViewports(1, &viewport);
    context->IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    context->VSSetShader(vs.Get(), nullptr, 0);
    context->PSSetShader(ps.Get(), nullptr, 0);
    context->PSSetConstantBuffers(0, 1, buffer.GetAddressOf());

    LARGE_INTEGER frequency;
    QueryPerformanceFrequency(&frequency);
    DEVMODEW mode{};
    mode.dmSize = sizeof(mode);
    EnumDisplaySettingsW(nullptr, ENUM_CURRENT_SETTINGS, &mode);
    std::printf("hwnd=%p %ux%u %luHz QPC=%lld adapter=%ls\n", hwnd, width, height,
        mode.dmDisplayFrequency, frequency.QuadPart, adapter_desc.Description);
    std::fflush(stdout);
    std::fputs("frame,deadline_qpc,present_start_qpc,present_end_qpc,qpc_hz,result,focused\n", csv);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    const auto focus_timeout = ticks() + 30 * frequency.QuadPart;
    while (GetForegroundWindow() != hwnd) {
        MSG msg{};
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if (ticks() >= focus_timeout) {
            std::fputs("fixture did not receive foreground focus\n", stderr);
            return 3;
        }
        Sleep(10);
    }
    if (timeBeginPeriod(1) != TIMERR_NOERROR) return 1;
    // Optional game-like variable frametimes (deterministic): FIXTURE_JITTER = +-fraction per frame,
    // FIXTURE_SPIKE = every Nth frame takes 2x. Content time follows the real deadline, like a game.
    char jitter_env[32] = "0", spike_env[32] = "0";
    GetEnvironmentVariableA("FIXTURE_JITTER", jitter_env, sizeof(jitter_env));
    GetEnvironmentVariableA("FIXTURE_SPIKE", spike_env, sizeof(spike_env));
    const double jitter = std::atof(jitter_env);
    const unsigned spike = static_cast<unsigned>(std::atoi(spike_env));
    unsigned rng = 12345u;
    long long next_deadline = 0;
    const auto start = ticks();
    bool running = true;
    while (running) {
        MSG msg{};
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) running = false;
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if (!running) break;
        auto deadline = start + frame.index * frequency.QuadPart / fps;
        if (jitter > 0.0 || spike > 0u) {
            if (frame.index > 0) {
                rng = rng * 1664525u + 1013904223u;
                const double u = (rng >> 8) / 8388608.0 - 1.0;
                double period = (1.0 + jitter * u) / fps;
                if (spike > 0u && frame.index % spike == 0u) period += 1.0 / fps;
                next_deadline += static_cast<long long>(period * frequency.QuadPart);
            }
            deadline = start + next_deadline;
            frame.fps = frame.index > 0 ? static_cast<float>(frame.index * frequency.QuadPart / static_cast<double>(next_deadline)) : static_cast<float>(fps);
        }
        auto remaining = deadline - ticks();
        while (remaining > frequency.QuadPart / 500) {
            Sleep(1);
            remaining = deadline - ticks();
        }
        while (ticks() < deadline) SwitchToThread();
        context->OMSetRenderTargets(1, target.GetAddressOf(), nullptr);
        context->UpdateSubresource(buffer.Get(), 0, nullptr, &frame, 0, 0);
        context->Draw(3, 0);
        const bool focused = GetForegroundWindow() == hwnd;
        const auto before = ticks();
        const HRESULT result = swapchain->Present(0, 0);
        const auto after = ticks();
        std::fprintf(csv, "%u,%lld,%lld,%lld,%lld,%ld,%d\n", frame.index, deadline,
            before, after, frequency.QuadPart, result, focused);
        std::fflush(csv);
        check(result, "Present");
        ++frame.index;
    }
    timeEndPeriod(1);
    std::fclose(csv);
}
