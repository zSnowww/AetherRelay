import React, { useEffect, useState } from 'react';
import { Smartphone, RefreshCw, Wifi, RotateCw } from 'lucide-react';
import { desktopApi } from '../api';
import type { Device, UsbHealthStatus } from '../types';

interface DeviceListProps {
  devices: Device[];
  selectedSerial: string;
  onSelect: (serial: string) => void;
  onRefresh: () => void;
  onOpenWireless?: () => void;
  onReconnectAdb?: () => void;
  onRestartAdb?: () => void;
  busy: boolean;
  showHelp: boolean;
  t: (key: any, values?: any) => string;
}

export function DeviceList({
  devices,
  selectedSerial,
  onSelect,
  onRefresh,
  onOpenWireless,
  onReconnectAdb,
  onRestartAdb,
  busy,
  showHelp,
  t,
}: DeviceListProps) {
  const [usbHealth, setUsbHealth] = useState<UsbHealthStatus | null>(null);
  useEffect(() => {
    if (!showHelp) {
      setUsbHealth(null);
      return;
    }
    void desktopApi.diagnoseUsbCable().then(setUsbHealth).catch(() => setUsbHealth(null));
  }, [showHelp]);
  const usable = devices.filter(d => d.state === 'device');

  return (
    <div className="panel">
      <div className="section-title">
        <div>
          <Smartphone size={18} />
          <h3>{t('selectDevice')}</h3>
        </div>
        <div className="section-actions">
          {onOpenWireless && (
            <button
              type="button"
              className="icon-button"
              onClick={onOpenWireless}
              title={t('wirelessAdbTitle')}
              aria-label={t('wirelessAdbTitle')}
            >
              <Wifi size={14} aria-hidden="true" />
            </button>
          )}
          {onReconnectAdb && (
            <button
              type="button"
              className="icon-button"
              onClick={onReconnectAdb}
              disabled={busy}
              title={t('adbReconnectBtn')}
              aria-label={t('adbReconnectBtn')}
            >
              <RotateCw size={14} aria-hidden="true" />
            </button>
          )}
          <button
            type="button"
            className="icon-button"
            onClick={onRefresh}
            disabled={busy}
            title={t('refresh')}
            aria-label={t('refresh')}
          >
            <RefreshCw size={14} className={busy ? "spin" : ""} aria-hidden="true" />
          </button>
        </div>
      </div>

      {showHelp && (
          <div className="device-help" role="status">
          <div>
            <strong>{t('connectDeviceTitle')}</strong>
          </div>
          <ol>
            <li>{t('connectDeviceStep1')}</li>
            <li>{t('connectDeviceStep2')}</li>
            <li>{t('connectDeviceStep3')}</li>
            <li>{t('connectDeviceStep4')}</li>
          </ol>
          <p>{t('connectDeviceTip')}</p>
          {usbHealth?.supported && usbHealth.chargeOnlySuspected && (
            <p style={{ color: '#fde68a', marginTop: 6 }}>
              No ADB USB interface detected (ff/42/01). Check for a charge-only cable or enable USB debugging.
            </p>
          )}
          {onRestartAdb && (
            <button
              type="button"
              className="secondary"
              style={{ marginTop: 10, minHeight: 34, fontSize: 10.5 }}
              onClick={onRestartAdb}
              disabled={busy}
            >
              {t('adbRestartServerBtn')}
            </button>
          )}
        </div>
      )}

      {devices.length === 0 ? (
        <div className="empty">
          <Smartphone size={32} opacity={0.5} />
          <strong>{t('waitingDevice')}</strong>
          <span>{t('enableUsbDebugging')}</span>
        </div>
      ) : (
        <div className="device-list">
          {devices.map((device) => {
            const isUsable = device.state === 'device';
            const isSelected = selectedSerial === device.serial;
            const stateLabel = isUsable
              ? t("connected")
              : device.state === "unauthorized"
              ? t("unauthorized")
              : device.state === "offline"
              ? t("deviceOffline")
              : device.state === "no permissions"
              ? t("deviceNoPermissions")
              : device.state;
            return (
              <button
                type="button"
                key={device.serial}
                className={`device ${isSelected ? 'selected' : ''} ${!isUsable ? 'unauthorized' : ''}`}
                onClick={() => isUsable && onSelect(device.serial)}
                disabled={!isUsable}
                title={!isUsable ? stateLabel : undefined}
              >
                <div className="phone-icon">
                  <Smartphone size={20} aria-hidden="true" />
                </div>
                <div className="device-copy">
                  <strong>{device.model || 'Android Device'}</strong>
                  <small>{device.serial}</small>
                </div>
                <em>{stateLabel}</em>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
