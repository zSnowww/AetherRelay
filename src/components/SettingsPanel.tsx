import React from 'react';
import { Settings2, MonitorPlay, CircleHelp } from 'lucide-react';
import { NativeMapperPanel } from './mapper/NativeMapperPanel';
import type { MirrorOptions, ToastNotification } from '../types';

interface SettingsPanelProps {
  options: MirrorOptions;
  setOptions: React.Dispatch<React.SetStateAction<MirrorOptions>>;
  onOpenTransparency?: () => void;
  onNotify?: (toast: Omit<ToastNotification, "id">) => void;
  t: (key: any, values?: any) => string;
}

export function SettingsPanel({ options, setOptions, onOpenTransparency, onNotify, t }: SettingsPanelProps) {
  const mode = options.mappingMode ?? "external";
  const isExternalMode = mode === "external";
  const isNativeMode = mode === "native";
  const updateOption = <K extends keyof MirrorOptions>(key: K, value: MirrorOptions[K]) => {
    setOptions((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <div className="panel">
      <div className="section-title">
        <div>
          <Settings2 size={18} aria-hidden="true" />
          <h3>{t('mirrorSettings')}</h3>
        </div>
      </div>

      <div className="mode-switch-block">
        <div className="mode-switch-label">{t('mappingMode')}</div>
        <div className="segmented-control" role="radiogroup" aria-label={t('mappingMode')}>
          <button
            type="button"
            role="radio"
            aria-checked={mode === 'external'}
            className={`segment-btn ${mode === 'external' ? "active" : ""}`}
            onClick={() => updateOption('mappingMode', 'external')}
          >
            {t('mappingModeExternal')}
          </button>
          <button
            type="button"
            role="radio"
            aria-checked={mode === 'direct'}
            className={`segment-btn ${mode === 'direct' ? "active" : ""}`}
            onClick={() => updateOption('mappingMode', 'direct')}
          >
            {t('mappingModeDirect')}
          </button>
          <button
            type="button"
            role="radio"
            aria-checked={mode === 'native'}
            className={`segment-btn ${mode === 'native' ? "active" : ""}`}
            onClick={() => updateOption('mappingMode', 'native')}
          >
            {t('mappingModeNative')}
          </button>
        </div>
        <p className="mode-switch-desc">
          {isNativeMode
            ? t('mappingModeNativeDesc')
            : isExternalMode
            ? t('mappingModeExternalDesc')
            : t('mappingModeDirectDesc')}
        </p>
      </div>

      <div className="settings-grid">
        {isExternalMode && (
          <label className="field">
            <div className="field-label-row">
              <span>{t('selectKeymapper')}</span>
              {onOpenTransparency && (
                <button
                  type="button"
                  className="field-inline-link"
                  onClick={(e) => { e.preventDefault(); onOpenTransparency(); }}
                  title={t('tabTransparency')}
                >
                  <CircleHelp size={12} aria-hidden="true" />
                  <span>{t('transparencyBadge')}</span>
                </button>
              )}
            </div>
            <select
              value={options.targetApp ?? "auto"}
              onChange={(e) => updateOption('targetApp', e.target.value)}
            >
              <option value="auto">{t('autoDetect')}</option>
              <option value="GG Mouse Pro">{t('ggMousePro')}</option>
              <option value="Panda Mouse Pro">{t('pandaMousePro')}</option>
              <option value="Panda Gamepad Pro">{t('pandaGamepadPro')}</option>
              <option value="Panda Touch Pro">{t('pandaTouchPro')}</option>
            </select>
          </label>
        )}

        <label className="field">
          <span>{t('maxResolution')}</span>
          <select 
            value={options.maxSize} 
            onChange={(e) => updateOption('maxSize', parseInt(e.target.value, 10))}
          >
            <option value="1280">1280p (4GB RAM)</option>
            <option value="1440">1440p (2K)</option>
            <option value="1600">1600p</option>
            <option value="1920">1920p</option>
            <option value="2560">2560p (4K)</option>
          </select>
        </label>
        
        <label className="field">
          <span>{t('videoBitrate')}</span>
          <select 
            value={options.videoBitRateMbps} 
            onChange={(e) => updateOption('videoBitRateMbps', parseInt(e.target.value, 10))}
          >
            <option value="8">8 Mbps</option>
            <option value="12">12 Mbps ({t('recommended')})</option>
            <option value="24">24 Mbps</option>
            <option value="48">48 Mbps</option>
          </select>
        </label>

        <label className="field">
          <span>{t('maxFps')}</span>
          <select 
            value={options.maxFps} 
            onChange={(e) => updateOption('maxFps', parseInt(e.target.value, 10))}
          >
            <option value="60">60 FPS ({t('recommended')})</option>
            <option value="90">90 FPS</option>
            <option value="120">120 FPS</option>
          </select>
        </label>
      </div>

      <div className="toggles" aria-label={t('mirrorSettings')}>
        <label className="toggle-row">
          {t('turnScreenOff')}
          <input 
            type="checkbox" 
            checked={options.turnScreenOff} 
            onChange={(e) => updateOption('turnScreenOff', e.target.checked)} 
          />
          <i />
        </label>
        <label className="toggle-row">
          {t('stayAwake')}
          <input 
            type="checkbox" 
            checked={options.stayAwake} 
            onChange={(e) => updateOption('stayAwake', e.target.checked)} 
          />
          <i />
        </label>
        <label className="toggle-row">
          {t('audioForwarding')}
          <input 
            type="checkbox" 
            checked={options.audio} 
            onChange={(e) => updateOption('audio', e.target.checked)} 
          />
          <i />
        </label>
        <label className="toggle-row">
          {t('alwaysOnTop')}
          <input
            type="checkbox"
            checked={options.alwaysOnTop}
            onChange={(e) => updateOption('alwaysOnTop', e.target.checked)}
          />
          <i />
        </label>
        <label className="toggle-row">
          {t('startFullscreen')}
          <input
            type="checkbox"
            checked={options.fullscreen}
            onChange={(e) => updateOption('fullscreen', e.target.checked)}
          />
          <i />
        </label>
        <label className="toggle-row">
          {t('noKeyRepeatLabel')}
          <input
            type="checkbox"
            checked={Boolean(options.noKeyRepeat)}
            onChange={(e) => updateOption('noKeyRepeat', e.target.checked)}
          />
          <i />
        </label>
        {isExternalMode && (
          <label className="toggle-row">
            {t('launchPmp')}
            <input
              type="checkbox"
              checked={options.launchPandaMousePro}
              onChange={(e) => updateOption('launchPandaMousePro', e.target.checked)}
            />
            <i />
          </label>
        )}
        {!isNativeMode && (
          <label className="toggle-row">
            Dual-process input window (--no-control)
            <input
              type="checkbox"
              checked={Boolean(options.dualProcessMode)}
              onChange={(e) => updateOption('dualProcessMode', e.target.checked)}
            />
            <i />
          </label>
        )}
      </div>

      {isNativeMode && (
        <NativeMapperPanel
          selectedSerial={options.serial}
          onNotify={onNotify}
          t={t}
        />
      )}

      <label className="experimental">
        <MonitorPlay size={22} aria-hidden="true" />
        <div>
          <strong>{t('virtualDisplayUnavailable')}</strong>
          <p>{t('virtualDisplayDescription')}</p>
        </div>
        <div className="experimental-toggle toggle-row">
          <input
            type="checkbox"
            checked={options.virtualDisplay}
            onChange={(e) => updateOption('virtualDisplay', e.target.checked)}
          />
          <i />
        </div>
      </label>

      {options.virtualDisplay && (
        <div className="virtual-display-extras">
          <label className="field">
            <span>{t('virtualDisplayPackageLabel')}</span>
            <input
              type="text"
              className="text-input"
              value={options.launchAppPackage ?? ""}
              onChange={(e) => updateOption('launchAppPackage', e.target.value)}
              placeholder={t('virtualDisplayPackagePlaceholder')}
            />
          </label>
          <label className="field">
            <span>{t('virtualDisplayDpiLabel')}</span>
            <select
              value={String(options.virtualDisplayDpi ?? 0)}
              onChange={(e) => updateOption('virtualDisplayDpi', Number(e.target.value))}
            >
              <option value="0">{t('dpiAuto')}</option>
              <option value="160">160 DPI</option>
              <option value="240">240 DPI</option>
              <option value="320">320 DPI</option>
            </select>
          </label>
        </div>
      )}

      <details className="mirror-guide">
        <summary><CircleHelp size={15} />{t('mirrorGuide')}</summary>
        <div className="guide-grid">
          <div><strong>{t('guideResolution')}</strong><p>{t('guideResolutionDescription')}</p></div>
          <div><strong>{t('guideBitrate')}</strong><p>{t('guideBitrateDescription')}</p></div>
          <div><strong>{t('guideFps')}</strong><p>{t('guideFpsDescription')}</p></div>
          <div><strong>{t('guideLatency')}</strong><p>{t('guideLatencyDescription')}</p></div>
        </div>
      </details>
    </div>
  );
}
