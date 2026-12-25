<!--
  GroupEditor (FanGroupCard, inventory 2.2) as System-Settings inset sections:
  Membership (device list with live RPM) · Mode · mode content. The group's
  name, rename and live duty live in its capsule (single home, no redundancy).
  Owns the group's undo history (Ctrl+Z anywhere in the editor).
-->
<script lang="ts">
  import ListChecks from 'lucide-svelte/icons/list-checks';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import Fan from 'lucide-svelte/icons/fan';
  import InsetGroup from '../../components/ui/InsetGroup.svelte';
  import Segmented from '../../components/ui/Segmented.svelte';
  import Slider from '../../components/ui/Slider.svelte';
  import Button from '../../components/ui/Button.svelte';
  import IconButton from '../../components/ui/IconButton.svelte';
  import CurveEditor from './CurveEditor.svelte';
  import PresetChips from './PresetChips.svelte';
  import NoiseBehavior from './NoiseBehavior.svelte';
  import SensorMix from './SensorMix.svelte';
  import PidTuner from './PidTuner.svelte';
  import DevicePickerModal from './DevicePickerModal.svelte';
  import { configStore } from '../../lib/stores/config.svelte';
  import { display } from '../../lib/stores/scrub.svelte';
  import { displayName, isFanGroupV2 } from '../../lib/identity';
  import { tempOf } from '../../lib/format';
  import { computePresetState, groupMatchesPreset } from '../../lib/presets';
  import { defaultMode, MODE_BLURB, MODE_LABEL, MODE_OPTIONS, mixTemp, sensorLabel, type ModeType } from './fanModes';
  import { dutyColor } from '../dashboard/overview';
  import type { FanGroupConfig, FanMode, FanPresetDef, HubSnapshot, TempSourceConfig } from '../../lib/types';

  interface Props {
    group: FanGroupConfig;
    color: string;
    /** 'all': this editor drives every group at once (membership is read-only, no delete) */
    scope?: 'group' | 'all';
    groupCount?: number;
    /** true when the groups currently differ, so the first group's settings are shown as the starting point */
    groupsDiffer?: boolean;
    /** true when the groups are not all in the same mode (All scope shows no selected mode / preset) */
    mixedModes?: boolean;
    /** All scope: undo snapshots/restores the whole group list, supplied by the page */
    snapshot?: () => string;
    restore?: (s: string) => void;
    /** All scope: the preset every curve group shares (null when they differ) */
    sharedPreset?: string | null;
    /** All scope: name of the group whose settings the editor started from */
    leadName?: string;
    /** All scope: bumping this remounts the Mode control (after a cancelled conversion) */
    controlKey?: number;
    /** lets the page push an undo checkpoint (after a confirmed conversion) */
    onready?: (api: { checkpoint: (key: string) => void }) => void;
    availableHubs: HubSnapshot[];
    availableSensors: string[];
    presets: FanPresetDef[];
    /** `intent` 'mode' = the user switched the control mode (All scope may convert groups, after confirming) */
    onchange: (g: FanGroupConfig, intent?: 'mode' | 'edit' | 'preset') => void;
    ondelete: () => void;
  }
  let {
    group,
    color,
    scope = 'group',
    groupCount = 1,
    groupsDiffer = false,
    mixedModes = false,
    snapshot,
    restore,
    sharedPreset = null,
    leadName,
    controlKey = 0,
    onready,
    availableHubs,
    availableSensors,
    presets,
    onchange,
    ondelete,
  }: Props = $props();
  const all = $derived(scope === 'all');

  // ------------------------------------------------------------------ undo
  let history = $state<string[]>([]);
  let lastKey = '';
  let lastAt = 0;
  function checkpoint(key: string) {
    const now = performance.now();
    if (key === lastKey && now - lastAt < 900) {
      lastAt = now;
      return;
    }
    lastKey = key;
    lastAt = now;
    history = [...history.slice(-49), snapshot ? snapshot() : JSON.stringify($state.snapshot(group))];
  }
  function undo() {
    const prev = history[history.length - 1];
    if (!prev) return;
    history = history.slice(0, -1);
    lastKey = '';
    if (restore) {
      restore(prev);
      return;
    }
    const g = JSON.parse(prev) as FanGroupConfig;
    onchange({ ...g, name: group.name });
  }
  // Load, Save and Revert start a new editing session: the undo history would
  // otherwise restore states the user never saw, so it is cleared.
  $effect(() => {
    void configStore.epoch;
    history = [];
    lastKey = '';
  });
  $effect(() => {
    onready?.({ checkpoint });
  });
  function onKey(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey) || e.shiftKey || e.key.toLowerCase() !== 'z') return;
    const t = e.target as HTMLElement;
    if (t.matches('input[type=text], textarea')) return;
    e.preventDefault();
    undo();
  }
  function change(next: FanGroupConfig, key: string, intent: 'edit' | 'preset' = 'edit') {
    checkpoint(key);
    onchange(next, intent);
  }

  // ------------------------------------------------------------- membership
  let pickerOpen = $state(false);
  let seeded = $state<string[]>([]);
  function seedIds(): string[] {
    if (isFanGroupV2(group)) return [...(group.device_ids ?? [])];
    const ids: string[] = [];
    const chans = group.channels ?? [];
    for (const hub of availableHubs) {
      if (group.hub_serial && hub.serial !== group.hub_serial) continue;
      for (const d of hub.devices) if (chans.includes(d.channel) && d.device_id) ids.push(d.device_id);
    }
    return ids;
  }
  function openPicker() {
    seeded = seedIds();
    pickerOpen = true;
  }
  function savePicker(ids: string[]) {
    pickerOpen = false;
    change({ ...group, device_ids: ids, channels: [], hub_serial: null }, `devices-${Date.now()}`);
  }

  const membership = $derived.by(() => {
    if (isFanGroupV2(group)) {
      const ids = group.device_ids ?? [];
      if (ids.length === 0) return 'No devices';
      return ids.map((id) => displayName(id, { config: configStore.config, snapshot: display.live })).join(', ');
    }
    const ch = group.channels ?? [];
    return ch.length === 0 ? 'No channels' : `Ch ${ch.join(', ')}`;
  });
  const memberCount = $derived(isFanGroupV2(group) ? (group.device_ids?.length ?? 0) : (group.channels?.length ?? 0));

  const snap = $derived(display.snapshot);
  /** Membership chips: one per device, with live RPM when the device reports one. */
  const members = $derived(
    isFanGroupV2(group)
      ? (group.device_ids ?? []).map((id) => ({
          id,
          name: displayName(id, { config: configStore.config, snapshot: display.live }),
          rpm: snap?.fans.find((f) => f.device_id === id)?.rpm ?? null,
        }))
      : [],
  );

  // ------------------------------------------------------------------ mode
  const modeType = $derived(group.mode.type);
  function setMode(t: ModeType) {
    if (t === group.mode.type && !mixedModes) return;
    // In All scope the page confirms first and takes the checkpoint itself.
    if (!all) checkpoint(`mode-${Date.now()}`);
    onchange({ ...group, mode: t === group.mode.type ? group.mode : defaultMode(t) }, 'mode');
  }
  function setMode2(m: FanMode, key: string) {
    change({ ...group, mode: m }, key);
  }
  function setSource(src: TempSourceConfig) {
    if (group.mode.type === 'fixed') return;
    onchange({ ...group, mode: { ...group.mode, temp_source: src } });
  }
  /**
   * The preset's sensor weights (cpu / gpu / water / board). Unavailable sensors are
   * kept so the Sensor Mix shows them as "referenced but not available"
   * (e.g. Water Priority without an inline water sensor falls back to CPU/GPU).
   * When none of them is available (Case airflow without a board sensor) the
   * group follows CPU/GPU, like the backend's apply_preset.
   */
  function presetSource(p: FanPresetDef): TempSourceConfig | null {
    const pairs = (
      [
        ['cpu', p.cpu_weight],
        ['gpu', p.gpu_weight],
        ['water_inline', p.water_weight],
        ['board_system', p.board_weight ?? 0],
      ] as [string, number][]
    ).filter(([, w]) => w > 0);
    if (!pairs.some(([id]) => availableSensors.includes(id))) {
      const fallback = (
        [
          ['cpu', 0.6],
          ['gpu', 0.4],
        ] as [string, number][]
      ).filter(([id]) => availableSensors.includes(id));
      if (fallback.length) return { sensors: fallback.map((x) => x[0]), weights: fallback.map((x) => x[1]) };
    }
    return pairs.length ? { sensors: pairs.map((x) => x[0]), weights: pairs.map((x) => x[1]) } : null;
  }
  function applyPreset(p: FanPresetDef) {
    if (group.mode.type !== 'curve') return;
    change(
      {
        ...group,
        mode: {
          ...group.mode,
          points: p.points.map((q) => ({ ...q })),
          hysteresis: p.hysteresis,
          ramp_rate: p.ramp_up,
          ramp_down_rate: p.ramp_down,
          power_feed_forward: (p.power_feed_forward ?? 0) > 0 ? p.power_feed_forward : null,
          temp_source: presetSource(p) ?? group.mode.temp_source,
        },
        preset_applied: p.id,
      },
      `preset-${Date.now()}`,
      'preset',
    );
  }
  // In All scope with mixed modes the editor starts from a curve group, so a
  // preset the curve groups share still lights up; nothing lights when the
  // lead group is not a curve.
  const activePreset = $derived(all ? sharedPreset : (presets.find((p) => groupMatchesPreset(group, p))?.id ?? null));
  const taggedPreset = $derived(group.preset_applied ? presets.find((p) => p.id === group.preset_applied) : undefined);
  const modifiedPreset = $derived(
    taggedPreset && computePresetState(configStore.config, taggedPreset, group.name) === 'modified' ? taggedPreset.id : null,
  );

  // ------------------------------------------------------------------ live
  const cpu = $derived(tempOf(snap, 'cpu'));
  /** "Mix" for a weighted mix, the sensor's own name when only one sensor drives the group. */
  const driveLabel = $derived.by(() => {
    if (group.mode.type === 'fixed') return 'Mix';
    const s = group.mode.temp_source.sensors;
    return s.length === 1 ? sensorLabel(s[0]) : 'Mix';
  });
  const mix = $derived(group.mode.type === 'fixed' ? null : mixTemp(group.mode.temp_source, snap?.temperatures));
  const mixMeta = $derived.by(() => {
    if (group.mode.type === 'fixed') return '';
    const w = group.mode.temp_source.weights;
    const n = group.mode.temp_source.sensors.length;
    const sum = group.mode.temp_source.sensors.reduce((a, _, i) => a + (w[i] ?? 1), 0);
    return `${n} active · Σ ${sum.toFixed(2)}`;
  });

  let noiseOpen = $state(false);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="editor" onkeydown={onKey} style:--gc={color}>
  <div class="sections">
    <div class="strip">
      <section class="seg mem" aria-label="Membership">
        <span class="tile" aria-hidden="true"><Fan size={14} strokeWidth={2.25} /></span>
        <span class="mlabel">Devices <span class="t3 num">{memberCount}</span></span>
        {#if all}
          <span class="allnote">
            {#if mixedModes}
              Mixed modes: edits reach the <b>{MODE_LABEL[modeType]}</b> groups. Pick a mode to convert the rest.
            {:else}
              Every change here sets all <b class="num">{groupCount}</b> groups.
            {/if}
            {#if groupsDiffer && leadName}<span class="t3" title="Whatever you change (the curve, noise behaviour or sensor mix) replaces theirs; everything else stays as each group has it.">{' '}Showing <b>{leadName}</b>'s settings; only what you change is written.</span>{/if}
          </span>
        {:else if members.length}
          <ul class="chips-m" aria-label={membership} title={membership}>
            {#each members as d (d.id)}
              <li class="dchip">
                <span class="dname">{d.name}</span>{#if d.rpm !== null}<span class="drpm num">{Math.round(d.rpm).toLocaleString('en-US')} rpm</span>{/if}
              </li>
            {/each}
          </ul>
        {:else}
          <span class="msub" title={membership}>{membership}</span>
        {/if}
        {#if !all}
          <div class="mbtns">
            <Button size="sm" icon={ListChecks} onclick={openPicker} title="Edit devices in this group">Edit devices</Button>
            <IconButton icon={Trash2} size="sm" label="Delete this fan group" class="del-btn" onclick={ondelete} />
          </div>
        {/if}
      </section>
      <section class="seg mode" aria-label="Mode" title={MODE_BLURB[modeType]}>
        <span class="mlabel">Mode</span>
        {#key controlKey}
          <Segmented options={MODE_OPTIONS} value={mixedModes ? ('' as ModeType) : modeType} label="Control mode" onchange={setMode} />
        {/key}
      </section>
    </div>

    {#if group.mode.type === 'fixed'}
      {@const m = group.mode}
      <InsetGroup title="Duty" footer={MODE_BLURB.fixed}>
        <div class="fixed">
          <div class="fixed-fig" style:--c={dutyColor(m.duty_percent)}>
            <span class="num">{m.duty_percent}</span><span class="unit">%</span>
          </div>
          <div class="fixed-sl">
            <Slider
              label="Duty"
              hideLabel
              min={0}
              max={100}
              step={1}
              value={m.duty_percent}
              format={(v) => `${v}%`}
              oninput={(v) => setMode2({ type: 'fixed', duty_percent: v }, 'fixed-duty')}
            />
            <div class="fixed-scale num" aria-hidden="true"><span>0%</span><span>50%</span><span>100%</span></div>
          </div>
        </div>
      </InsetGroup>
    {:else if group.mode.type === 'curve'}
      {@const m = group.mode}
      <InsetGroup title="Curve">
        {#snippet action()}
          {#if presets.length}
            <PresetChips {presets} active={activePreset} modified={modifiedPreset} {color} {availableSensors} onapply={applyPreset} />
          {/if}
        {/snippet}
        <CurveEditor
          points={m.points}
          hysteresis={m.hysteresis}
          {color}
          currentTemp={cpu}
          mixTemp={mix}
          driveLabel={driveLabel}
          canUndo={history.length > 0}
          onundo={undo}
          oncheckpoint={checkpoint}
          onchange={(points) => onchange({ ...group, mode: { ...m, points } })}
        />
      </InsetGroup>

      <div class="panel">
        <NoiseBehavior
          bind:open={noiseOpen}
          hysteresis={m.hysteresis}
          rampUp={m.ramp_rate}
          rampDown={m.ramp_down_rate ?? null}
          feedForward={m.power_feed_forward ?? 0}
          onchange={(v) =>
            change(
              {
                ...group,
                mode: {
                  ...m,
                  hysteresis: v.hysteresis,
                  ramp_rate: v.rampUp,
                  ramp_down_rate: v.rampDown,
                  power_feed_forward: v.feedForward > 0 ? v.feedForward : null,
                },
              },
              `noise-${Date.now()}`,
            )}
        />
      </div>

      <InsetGroup title="Sensor Mix">
        {#snippet action()}<span class="sec-meta num">{mixMeta}</span>{/snippet}
        <SensorMix source={m.temp_source} {availableSensors} temps={snap?.temperatures} onchange={setSource} oncheckpoint={checkpoint} />
      </InsetGroup>
    {:else}
      {@const m = group.mode}
      <InsetGroup title="PID">
        <PidTuner
          targetTemp={m.target_temp}
          kp={m.kp}
          ki={m.ki}
          kd={m.kd}
          minDuty={m.min_duty}
          maxDuty={m.max_duty}
          liveTemp={mix}
          liveLabel={driveLabel}
          oncheckpoint={checkpoint}
          onchange={(v) =>
            onchange({
              ...group,
              mode: {
                ...m,
                target_temp: v.targetTemp,
                kp: v.kp,
                ki: v.ki,
                kd: v.kd,
                min_duty: v.minDuty,
                max_duty: v.maxDuty,
              },
            })}
        />
      </InsetGroup>

      <InsetGroup title="Sensor Mix">
        {#snippet action()}<span class="sec-meta num">{mixMeta}</span>{/snippet}
        <SensorMix source={m.temp_source} {availableSensors} temps={snap?.temperatures} onchange={setSource} oncheckpoint={checkpoint} />
      </InsetGroup>
    {/if}

  </div>
</div>

<DevicePickerModal
  bind:open={pickerOpen}
  title="Devices in {group.name}"
  groupName={group.name}
  selected={seeded}
  {availableHubs}
  config={configStore.config}
  onsave={savePicker}
  oncancel={() => (pickerOpen = false)}
/>

<style>
  .editor {
    min-width: 0;
  }
  .editor :global(.ig-action) {
    min-width: 0;
  }

  .chips-m {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .dchip {
    display: inline-flex;
    gap: 7px;
    height: 26px;
    padding: 0 10px;
    align-items: center;
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.04);
    box-shadow: inset 0 0 0 1px var(--hair-strong);
    font-size: 12px;
    white-space: nowrap;
  }
  .dname {
    color: var(--t1);
    font-weight: 500;
  }
  .drpm {
    font: 500 10.5px var(--font-mono);
    letter-spacing: 0.04em;
    color: var(--t3);
  }
  .strip {
    display: flex;
    align-items: stretch;
    min-height: 56px;
    border-radius: 16px;
    background: var(--panel-grid), var(--panel);
    box-shadow:
      inset 0 0 0 1px var(--hair-strong),
      0 24px 48px -32px rgb(0 0 0 / 0.9);
  }
  .seg {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 18px;
    min-width: 0;
  }
  .seg.mem {
    flex: 1 1 auto;
  }
  .seg.mode {
    flex: none;
    box-shadow: inset 1px 0 0 var(--hair);
    padding-left: 18px;
  }
  .seg .msub {
    flex: 1;
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    -webkit-line-clamp: unset;
    line-clamp: unset;
  }
  .seg .mlabel {
    flex: none;
  }
  .mode .mlabel,
  .mem .mlabel {
    font: 500 11px var(--font-mono);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--t2);
  }
  .mem .mlabel .num {
    color: var(--t1);
    margin-left: 2px;
  }

  .sections {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .sec-meta {
    font: 500 11px var(--font-mono);
    letter-spacing: 0.08em;
    color: var(--t3);
  }
  .panel {
    border-radius: 16px;
    background: var(--panel-grid), var(--panel);
    box-shadow:
      inset 0 0 0 1px var(--hair-strong),
      0 24px 48px -32px rgb(0 0 0 / 0.9);
    margin-top: -8px;
  }

  .tile {
    flex: none;
    width: 26px;
    height: 26px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    background: rgba(255, 255, 255, 0.05);
    box-shadow: inset 0 0 0 1px var(--hair-strong);
    color: var(--gc);
  }
  .mlabel {
    font-size: 13px;
    font-weight: 500;
    line-height: 18px;
    color: var(--t1);
  }
  .msub {
    font-size: 12px;
    line-height: 17px;
    color: var(--t3);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .mbtns {
    flex: none;
    display: flex;
    gap: 6px;
  }
  .allnote {
    flex: 1;
    min-width: 0;
    font-size: 12.5px;
    line-height: 17px;
    color: var(--t2);
  }
  .allnote b {
    color: var(--t1);
    font-weight: 600;
  }
  .mbtns :global(.del-btn) {
    color: var(--error-text);
  }
  .mbtns :global(.del-btn:hover:not(:disabled)) {
    background: var(--error-surface);
  }

  .fixed {
    display: flex;
    align-items: center;
    gap: 32px;
    padding: 18px 20px 20px;
  }
  .fixed-fig .unit {
    font-weight: 400;
    color: var(--t3);
    margin-left: 4px;
    font-size: 15px;
  }
  .fixed-fig {
    flex: none;
    width: 112px;
    display: flex;
    align-items: baseline;
  }
  .fixed-fig .num {
    font-weight: 300;
    font-size: 40px;
    line-height: 1;
    letter-spacing: -0.04em;
    color: color-mix(in oklab, var(--c) 35%, #fff);
    text-shadow: 0 0 28px color-mix(in oklab, var(--c) 40%, transparent);
    transition: color 0.6s;
  }
  .fixed-sl {
    flex: 1;
    min-width: 0;
  }
  .fixed-sl :global(.val) {
    display: none;
  }
  .fixed-scale {
    display: flex;
    justify-content: space-between;
    margin-top: 4px;
    font-size: 11px;
    color: var(--t3);
  }
</style>
