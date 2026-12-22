import {useDialogFocus} from "../hooks/useDialogFocus"
import { useCallback, useEffect, useState } from "react";
import { RefreshCw, Usb, Wifi, WifiOff, X } from "lucide-react";
import { desktopApi } from "../api";
import { describeBackendError, type Translator } from "../i18n";
import type { Device, MdnsDevice, ToastNotification } from "../types";

interface WirelessAdbModalProps {
  isOpen: boolean;
  onClose: () => void;
  devices: Device[];
  selectedSerial: string;
  onRefreshDevices: () => Promise<unknown>;
  onNotify?: (toast: Omit<ToastNotification, "id">) => void;
  t: Translator;
}

type WirelessTab = "pair" | "connect" | "tcpip";

export function WirelessAdbModal({
  isOpen,
  onClose,
  devices,
  selectedSerial,
  onRefreshDevices,
  onNotify,
  t,
}: WirelessAdbModalProps) {
  const [tab, setTab] = useState<WirelessTab>("pair");
  const [mdns, setMdns] = useState<MdnsDevice[]>([]);
  const [scanning, setScanning] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [endpoint, setEndpoint] = useState("");
  const [code, setCode] = useState("");

  useEffect(() => {
    if (!isOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isOpen, onClose]);

  const scanMdns = useCallback(async () => {
    setScanning(true);
    setError(null);
    try {
      setMdns(await desktopApi.listMdnsServices());
    } catch (reason) {
      setError(describeBackendError(t, reason));
    } finally {
      setScanning(false);
    }
  }, [t]);

  useEffect(() => {
    if (isOpen) {
      setError(null);
    }
  }, [isOpen]);

  const focusRoot=useDialogFocus(isOpen)
  if (!isOpen) return null;

  const wifiDevices = devices.filter((d) => d.serial.includes(":"));
  const usbSelected = Boolean(selectedSerial && !selectedSerial.includes(":"));

  async function handlePair(e: React.FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await desktopApi.adbPair(endpoint, code);
      onNotify?.({
        type: "success",
        tag: "WIRELESS",
        message: t("wirelessPairSuccess", { endpoint }),
      });
      setCode("");
      await scanMdns();
      await onRefreshDevices();
    } catch (reason) {
      setError(describeBackendError(t, reason));
    } finally {
      setBusy(false);
    }
  }

  async function handleConnect(e: React.FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await desktopApi.adbConnect(endpoint);
      onNotify?.({
        type: "success",
        tag: "WIRELESS",
        message: t("wirelessConnectSuccess", { endpoint }),
      });
      await onRefreshDevices();
    } catch (reason) {
      setError(describeBackendError(t, reason));
    } finally {
      setBusy(false);
    }
  }

  async function handleDisconnect(target: string) {
    setBusy(true);
    setError(null);
    try {
      await desktopApi.adbDisconnect(target);
      onNotify?.({
        type: "info",
        tag: "WIRELESS",
        message: t("wirelessDisconnectSuccess", { endpoint: target }),
      });
      await onRefreshDevices();
    } catch (reason) {
      setError(describeBackendError(t, reason));
    } finally {
      setBusy(false);
    }
  }

  async function handleEnableTcpip() {
    if (!usbSelected) return;
    setBusy(true);
    setError(null);
    try {
      const target = await desktopApi.adbEnableTcpip(selectedSerial, 5555);
      onNotify?.({
        type: "success",
        tag: "WIRELESS",
        message: t("wirelessTcpipSuccess", { endpoint: target }),
      });
      await onRefreshDevices();
    } catch (reason) {
      setError(describeBackendError(t, reason));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div ref={focusRoot} className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="wireless-modal-title" onClick={onClose}>
      <div className="activation-modal wireless-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div className="modal-title-row">
            <div className="modal-badge idle">
              <Wifi size={16} aria-hidden="true" />
              <span id="wireless-modal-title">{t("wirelessAdbTitle")}</span>
            </div>
          </div>
          <button type="button" className="modal-close-btn" onClick={onClose} aria-label={t("close")}>
            <X size={16} aria-hidden="true" />
          </button>
        </div>

        <div className="modal-tabs" role="tablist" aria-label={t("wirelessAdbTitle")}>
          <button type="button" role="tab" aria-selected={tab === "pair"} className={`modal-tab ${tab === "pair" ? "active" : ""}`} onClick={() => setTab("pair")}>
            {t("wirelessTabPair")}
          </button>
          <button type="button" role="tab" aria-selected={tab === "connect"} className={`modal-tab ${tab === "connect" ? "active" : ""}`} onClick={() => setTab("connect")}>
            {t("wirelessTabConnect")}
          </button>
          <button type="button" role="tab" aria-selected={tab === "tcpip"} className={`modal-tab ${tab === "tcpip" ? "active" : ""}`} onClick={() => setTab("tcpip")}>
            {t("wirelessTabTcpip")}
          </button>
        </div>

        <div className="modal-body">
          <p className="wireless-subtitle">{t("wirelessSubtitle")}</p>

          {error && (
            <div className="activation-banner error" role="alert">
              <div className="banner-copy">
                <span>{error}</span>
              </div>
            </div>
          )}

          {tab === "pair" && (
            <form className="wireless-form" onSubmit={(e) => void handlePair(e)}>
              <div className="wireless-field-grid">
                <label className="field">
                  <span>{t("wirelessEndpointLabel")}</span>
                  <input
                    className="text-input"
                    type="text"
                    value={endpoint}
                    onChange={(e) => setEndpoint(e.target.value)}
                    placeholder="192.168.1.42:37123"
                    required
                  />
                </label>
                <label className="field">
                  <span>{t("wirelessCodeLabel")}</span>
                  <input
                    className="text-input"
                    type="text"
                    inputMode="numeric"
                    value={code}
                    onChange={(e) => setCode(e.target.value.replace(/\D/g, "").slice(0, 6))}
                    placeholder="123456"
                    required
                  />
                </label>
              </div>
              <div className="wireless-actions-row">
                <button type="button" className="secondary" onClick={() => void scanMdns()} disabled={scanning || busy}>
                  <RefreshCw size={14} className={scanning ? "spin" : ""} aria-hidden="true" />
                  {t("wirelessDiscoverBtn")}
                </button>
                <button type="submit" className="primary" disabled={busy || !endpoint.trim() || code.length < 6}>
                  <Wifi size={15} aria-hidden="true" />
                  {t("wirelessPairBtn")}
                </button>
              </div>
            </form>
          )}

          {tab === "connect" && (
            <form className="wireless-form" onSubmit={(e) => void handleConnect(e)}>
              <label className="field">
                <span>{t("wirelessEndpointLabel")}</span>
                <input
                  className="text-input"
                  type="text"
                  value={endpoint}
                  onChange={(e) => setEndpoint(e.target.value)}
                  placeholder="192.168.1.42:5555"
                  required
                />
              </label>
              <div className="wireless-actions-row">
                <button type="button" className="secondary" onClick={() => void scanMdns()} disabled={scanning || busy}>
                  <RefreshCw size={14} className={scanning ? "spin" : ""} aria-hidden="true" />
                  {t("wirelessDiscoverBtn")}
                </button>
                <button type="submit" className="primary" disabled={busy || !endpoint.trim()}>
                  <Wifi size={15} aria-hidden="true" />
                  {t("wirelessConnectBtn")}
                </button>
              </div>
            </form>
          )}

          {tab === "tcpip" && (
            <div className="wireless-form">
              <p className="wireless-subtitle">{t("wirelessTcpipHint")}</p>
              <div className="wireless-actions-row">
                <button type="button" className="primary" onClick={() => void handleEnableTcpip()} disabled={busy || !usbSelected}>
                  <Usb size={15} aria-hidden="true" />
                  {t("wirelessEnableTcpipBtn")}
                </button>
              </div>
            </div>
          )}

          {tab !== "tcpip" && (
            <div className="wireless-list-block">
              {mdns.length === 0 ? (
                <p className="wireless-empty">{t("wirelessNoServices")}</p>
              ) : (
                <div className="wireless-list">
                  {mdns.map((svc) => (
                    <button
                      key={`${svc.serviceType}-${svc.endpoint}`}
                      type="button"
                      className="wireless-item"
                      onClick={() => setEndpoint(svc.endpoint)}
                    >
                      <strong>{svc.name}</strong>
                      <small>{svc.endpoint}</small>
                      <span className="preset-badge idle">
                        {svc.serviceType.includes("pairing") ? "pair" : "connect"}
                      </span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          )}

          {wifiDevices.length > 0 && (
            <div className="wireless-list-block">
              <div className="wireless-list">
                {wifiDevices.map((dev) => (
                  <div key={dev.serial} className="wireless-connected-row">
                    <div>
                      <strong>{dev.model || dev.serial}</strong>
                      <small>{dev.serial}</small>
                    </div>
                    <button type="button" className="secondary danger-action" onClick={() => void handleDisconnect(dev.serial)} disabled={busy}>
                      <WifiOff size={14} aria-hidden="true" />
                      {t("wirelessDisconnectBtn")}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        <div className="modal-footer">
          <div className="footer-right">
            <button type="button" className="secondary" onClick={onClose}>
              {t("close")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
