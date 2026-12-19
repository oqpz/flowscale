import {useEffect} from 'react';
import {CpuChipIcon, DocumentTextIcon, PlayIcon, SparklesIcon, StopIcon, XMarkIcon} from '@heroicons/react/24/outline';
import {useAnnounce} from '@astryxdesign/core/hooks';
import {
  formatHotkeyDisplay,
  type HotkeyBinding,
  type NavSection,
  type ScalingProfile,
  type TelemetryState,
} from '../types';
import {FlowButton} from './ui/FlowControls';
import {useSlidingPill} from './ui/useSlidingPill';
import {M3Icon, M3LogoScallop, type M3IconName} from './ui/M3Icons';
import type {UiTheme} from '../uiTheme';

export interface AppHeaderProps {
  activeNav: NavSection;
  onNavChange: (nav: NavSection) => void;
  activeProfile: ScalingProfile;
  telemetry: TelemetryState;
  countdownSeconds: number | null;
  hotkey: HotkeyBinding;
  onStartCountdown: () => void;
  onCancelCountdown: () => void;
  onStopScaling: () => void;
  onOpenLog: () => void;
  onOpenStats: () => void;
  christmasTheme: boolean;
  onToggleChristmas: () => void;
  uiTheme: UiTheme;
  onToggleUiTheme: (origin: HTMLElement) => void;
}

const NAV_TABS: Array<{id: NavSection; label: string; icon: M3IconName}> = [
  {id: 'profiles', label: 'Profiles', icon: 'layers'},
  {id: 'settings', label: 'Settings', icon: 'tune'},
  {id: 'manual', label: 'Information', icon: 'info'},
  {id: 'configs', label: 'Config', icon: 'terminal'},
];

function getTelemetryDot(
  telemetry: TelemetryState,
  countdownSeconds: number | null,
): {variant: 'neutral' | 'accent' | 'success' | 'danger'; label: string} {
  if (countdownSeconds !== null || telemetry.status === 'countdown') {
    return {variant: 'accent', label: 'Countdown'};
  }
  switch (telemetry.status) {
    case 'active':
      return {variant: 'success', label: 'Active'};
    case 'paused':
      return {variant: 'neutral', label: 'Paused'};
    case 'error':
      return {variant: 'danger', label: 'Error'};
    default:
      return {variant: 'neutral', label: 'Idle'};
  }
}

export function AppHeader({
  activeNav,
  onNavChange,
  activeProfile,
  telemetry,
  countdownSeconds,
  hotkey,
  onStartCountdown,
  onCancelCountdown,
  onStopScaling,
  onOpenLog,
  onOpenStats,
  christmasTheme,
  onToggleChristmas,
  uiTheme,
  onToggleUiTheme,
}: AppHeaderProps) {
  const announce = useAnnounce();
  const navRef = useSlidingPill<HTMLElement>(activeNav);
  const isCountingDown = countdownSeconds !== null || telemetry.status === 'countdown';
  const isScaling = telemetry.status === 'active' || telemetry.status === 'paused';
  const remainingSeconds = countdownSeconds ?? telemetry.countdown_seconds ?? 5;
  const dot = getTelemetryDot(telemetry, countdownSeconds);
  const kbdKeys = formatHotkeyDisplay(hotkey).split(' + ');

  useEffect(() => {
    if (telemetry.status === 'active') {
      announce(`Scaling active for ${telemetry.target_title ?? 'target window'}`);
    } else if (telemetry.status === 'paused') {
      announce('Scaling paused while target window is unfocused');
    } else if (telemetry.status === 'error') {
      announce(`Scaling failed: ${telemetry.error_message || 'engine error'}`, 'assertive');
    }
  }, [telemetry.status, telemetry.target_title, telemetry.error_message, announce]);

  const hasResolution =
    telemetry.input_width &&
    telemetry.input_height &&
    telemetry.output_width &&
    telemetry.output_height;

  return (
    <header style={{width: '100%', flexShrink: 0}}>
      <div className="fs-header">
        <div className="fs-brand">
          <button
            type="button"
            className="fs-brand-duck-wrap fs-brand-logo"
            aria-label="Material 3 theme"
            aria-pressed={uiTheme === 'material3'}
            title={uiTheme === 'material3' ? 'Switch to Classic' : 'Switch to Material 3'}
            onClick={(e) => onToggleUiTheme(e.currentTarget)}
          >
            <M3LogoScallop />
            <img
              src="./flowscale-duck.png"
              alt="FlowScale"
              className="fs-brand-duck"
              width={32}
              height={32}
            />
            {christmasTheme && (
              <svg className="fs-santa-hat" viewBox="0 0 24 22" aria-hidden="true">
                <path d="M3.5 16.5C5 6 11 2.5 18.5 3.5c-1.5 4 .5 8.5 3 13Z" fill="#d62f2f" />
                <rect x="1.5" y="15" width="21" height="5.5" rx="2.75" fill="#fff" stroke="#d8dee8" strokeWidth=".6" />
                <circle cx="19" cy="4" r="3" fill="#fff" stroke="#d8dee8" strokeWidth=".6" />
              </svg>
            )}
          </button>
          <div style={{minWidth: 0}}>
            <div className="fs-brand-title">Flow Scale</div>
            <div className="fs-brand-profile" title={activeProfile.title}>
              {activeProfile.title}
            </div>
          </div>
        </div>

        <nav ref={navRef} className="fs-nav-pills" role="tablist" aria-label="Primary sections">
          <span className="fs-slide-pill" aria-hidden="true" />
          {NAV_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={activeNav === tab.id}
              data-text={tab.label}
              className="fs-nav-pill"
              onClick={() => onNavChange(tab.id)}
            >
              <span className="fs-nav-pill-label">
                <M3Icon name={tab.icon} />
                {tab.label}
              </span>
            </button>
          ))}
        </nav>

        <div className="fs-header-actions">
          <div className="fs-status-chip" title="Engine status">
            <span className="fs-dot" data-variant={dot.variant} />
            {isCountingDown ? (
              <span>Scaling in {remainingSeconds}s</span>
            ) : telemetry.status === 'active' ? (
              <span>
                {telemetry.target_title ?? 'Target'}
                {hasResolution
                  ? ` · ${telemetry.input_width}×${telemetry.input_height} → ${telemetry.output_width}×${telemetry.output_height}`
                  : ''}
                {` · ${telemetry.captured_fps ?? '--'}/${telemetry.presented_fps ?? '--'} FPS`}
              </span>
            ) : telemetry.status === 'paused' ? (
              <span>Paused ({telemetry.foreground_title || 'unfocused'})</span>
            ) : telemetry.status === 'error' ? (
              <span style={{color: 'var(--fs-danger)'}}>Error</span>
            ) : (
              <span>Idle</span>
            )}
          </div>

          <FlowButton
            label="Log"
            variant="secondary"
            size="sm"
            title="Session log: frame rate, frames lost, generation time and active settings"
            icon={<DocumentTextIcon width={15} height={15} />}
            onClick={onOpenLog}
          />

          <FlowButton
            label="Stats"
            variant="secondary"
            size="sm"
            title="Live CPU, RAM, VRAM, 1% low and dropped frame stats"
            icon={<CpuChipIcon width={15} height={15} />}
            onClick={onOpenStats}
          />

          <FlowButton
            label="Snow"
            variant="secondary"
            size="sm"
            title={christmasTheme ? 'Turn the Christmas theme off' : 'Turn the Christmas theme on'}
            ariaLabel="Toggle Christmas theme"
            icon={uiTheme === 'material3' ? <M3Icon name="snow" /> : <SparklesIcon width={15} height={15} />}
            onClick={onToggleChristmas}
          />

          <div className="fs-kbd-group" aria-label={`Hotkey ${hotkey.display}`}>
            {kbdKeys.map((k) => (
              <kbd key={k} className="fs-kbd">
                {k}
              </kbd>
            ))}
          </div>

          {uiTheme === 'material3' ? (
            <FlowButton
              className="fs-scale-action"
              label={isCountingDown ? 'Cancel' : isScaling ? 'Stop scaling' : 'Scale'}
              variant={isCountingDown ? 'secondary' : isScaling ? 'danger' : 'primary'}
              size="sm"
              icon={
                <span className="m3-only m3-swap m3-action-swap" data-action={isCountingDown ? 'cancel' : isScaling ? 'stop' : 'play'}>
                  <M3Icon name="play" className="m3-action-play" />
                  <M3Icon name="stop" className="m3-action-stop" />
                  <M3Icon name="cancel" className="m3-action-cancel" />
                </span>
              }
              onClick={isCountingDown ? onCancelCountdown : isScaling ? onStopScaling : onStartCountdown}
            />
          ) : isCountingDown ? (
            <FlowButton
              label="Cancel"
              variant="secondary"
              size="sm"
              icon={<XMarkIcon width={15} height={15} />}
              onClick={onCancelCountdown}
            />
          ) : isScaling ? (
            <FlowButton
              label="Stop scaling"
              variant="danger"
              size="sm"
              icon={<StopIcon width={15} height={15} />}
              onClick={onStopScaling}
            />
          ) : (
            <FlowButton
              label="Scale"
              variant="primary"
              size="sm"
              icon={<PlayIcon width={15} height={15} />}
              onClick={onStartCountdown}
            />
          )}
        </div>
      </div>

      {isCountingDown && (
        <div className="fs-countdown-banner" role="status">
          <span>
            <strong>Scaling starts in {remainingSeconds}s</strong> — click into your windowed or borderless game window now.
          </span>
          <FlowButton label="Cancel" variant="secondary" size="sm" onClick={onCancelCountdown} />
        </div>
      )}

      {telemetry.status === 'error' && (
        <div
          role="alert"
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 12,
            padding: '8px 20px',
            backgroundColor: 'var(--fs-danger-soft)',
            borderBottom: '1px solid rgba(239, 68, 68, 0.35)',
            fontSize: 12.5,
          }}
        >
          <span>
            <strong>Scaling failed:</strong>{' '}
            {telemetry.error_message || 'Could not capture or present target window'}
          </span>
          <FlowButton label="Retry" variant="secondary" size="sm" onClick={onStartCountdown} />
        </div>
      )}
    </header>
  );
}
