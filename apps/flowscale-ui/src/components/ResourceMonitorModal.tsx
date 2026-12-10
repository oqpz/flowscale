import {type CSSProperties, useEffect, useState} from 'react';
import {ArrowPathIcon, CheckIcon, ClipboardDocumentIcon} from '@heroicons/react/24/outline';
import {formatResourceSummary, summarize, type SessionLog} from '../sessionLog.js';
import type {ScalingProfile} from '../types';
import {FlowButton, FlowModal} from './ui/FlowControls';

const REFRESH_MS = 500;
const DASH = '—';

const mb = (v: number | undefined) => (v === undefined ? DASH : `${v.toFixed(0)} MB`);

export function ResourceMonitorModal({
  isOpen,
  onClose,
  log,
  getProfile,
  onReset,
}: {
  isOpen: boolean;
  onClose: () => void;
  log: SessionLog;
  /** Profile the engine is running (read on each refresh, it can change mid-run). */
  getProfile: () => ScalingProfile;
  onReset: () => void;
}) {
  // The log lives in a ref fed by telemetry ticks; re-read it on a timer only while open.
  const [now, setNow] = useState(() => performance.now());
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    setNow(performance.now());
    const id = window.setInterval(() => setNow(performance.now()), REFRESH_MS);
    return () => window.clearInterval(id);
  }, [isOpen]);

  useEffect(() => {
    if (!copied) return;
    const id = window.setTimeout(() => setCopied(false), 1400);
    return () => window.clearTimeout(id);
  }, [copied]);

  const profile = getProfile();
  const sections = summarize(log, profile, now);
  const get = (title: string, label: string) =>
    sections.find((s) => s.title === title)?.rows.find(([l]) => l === label)?.[1] ?? DASH;
  const R = 'Resources (FlowScale)';
  const r = log.latestResources ?? undefined;
  const budget = r && r.vram_budget_mb > 0 ? r.vram_budget_mb : undefined;

  const cards: Array<{title: string; live: string; rows: Array<[string, string]>}> = [
    {
      title: 'CPU usage (FlowScale)',
      live: r ? `${r.cpu_percent.toFixed(1)}%` : DASH,
      rows: [['Avg · min · max (peak)', get(R, 'CPU')]],
    },
    {
      title: 'RAM usage (FlowScale)',
      live: mb(r?.ram_mb),
      rows: [
        ['Avg · min · max (peak)', get(R, 'RAM (working set)')],
        ['Private commit', mb(r?.ram_private_mb)],
      ],
    },
    {
      title: 'VRAM usage (FlowScale GPU)',
      live: budget ? mb(r?.vram_mb) : DASH,
      rows: [
        ['Avg · min · max (peak)', get(R, 'VRAM (dedicated)')],
        ['GPU budget', mb(budget)],
      ],
    },
    {
      title: 'Pacing & 1% low',
      live: log.latestPresentedFps > 0 ? `${log.latestPresentedFps.toFixed(1)} FPS` : DASH,
      rows: [
        ['1% low (avg · worst)', get('Frame rate', '1% low')],
        ['Worst 1% low at', get('Frame rate', 'Worst 1% low at')],
        ['Active-content 1% low', get('Frame rate', 'Active-content 1% low')],
        ['GPU ms (avg · fastest · slowest)', get('Generation time (GPU)', 'Total per frame')],
        ['Dropped outputs', get('Frames lost', 'Dropped outputs')],
        ['Missed vs target (est.)', get('Frames lost', 'Missed vs target (est.)')],
      ],
    },
  ];

  return (
    <FlowModal
      isOpen={isOpen}
      wide
      title="Stats"
      subtitle={log.runs ? `Run ${log.runs} · ${log.status} · updates live` : 'Live process usage · start scaling to record a run'}
      onClose={onClose}
      footer={
        <>
          <FlowButton
            label="Reset"
            variant="ghost"
            size="sm"
            icon={<ArrowPathIcon width={15} height={15} />}
            onClick={() => {
              onReset();
              setNow(performance.now());
            }}
          />
          <FlowButton
            label={copied ? 'Copied' : 'Copy stats'}
            variant="secondary"
            size="sm"
            className={copied ? 'fs-pulse-success' : ''}
            icon={
              <span className="fs-icon-swap" data-swapped={copied || undefined}>
                <ClipboardDocumentIcon width={15} height={15} />
                <CheckIcon width={15} height={15} />
              </span>
            }
            onClick={() => {
              void navigator.clipboard
                ?.writeText(formatResourceSummary(log, profile, performance.now()))
                .then(() => setCopied(true));
            }}
          />
          <FlowButton label="Close" variant="primary" size="sm" onClick={onClose} />
        </>
      }
    >
      <div className="fs-log-body">
        <div className="fs-log-grid">
          {cards.map((card, idx) => (
            <section
              key={card.title}
              className="fs-log-section fs-stagger-row"
              style={{'--stagger-index': idx} as CSSProperties}
            >
              <h3 className="fs-log-heading">{card.title}</h3>
              <div className="fs-stat-live fs-tabular">{card.live}</div>
              <dl className="fs-log-rows">
                {card.rows.map(([label, value]) => (
                  <div key={label} className="fs-log-row">
                    <dt>{label}</dt>
                    <dd className="fs-tabular">{value}</dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      </div>
    </FlowModal>
  );
}
