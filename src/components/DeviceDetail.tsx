import { useState } from "react";
import { desktopApi } from "../api";
import { describeBackendError, type Translator } from "../i18n";
import type { Device, VideoEncoderInfo } from "../types";
export function DeviceDetail({
  device,
  t,
  alias,
  rename,
}: {
  device: Device;
  t: Translator;
  alias: string;
  rename: (name: string) => void;
}) {
  const [list, setList] = useState<VideoEncoderInfo[]>();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  async function scan() {
    setLoading(true);
    setError("");
    try {
      setList(await desktopApi.listVideoEncoders(device.serial));
    } catch (e) {
      setError(describeBackendError(t, e));
    } finally {
      setLoading(false);
    }
  }
  return (
    <details className="group">
      <summary>{t("detailsNav")}</summary>
      <div className="line">
        <label className="field">
          <span>{t("deviceAlias")}</span>
          <input
            type="text"
            value={alias}
            maxLength={64}
            placeholder={device.model || "Android"}
            onChange={(e) => rename(e.target.value)}
          />
        </label>
        <code>
          {device.serial} · {device.product} · {device.connection} · {device.state}
        </code>
        <button className="secondary" disabled={loading} onClick={scan}>
          {loading ? t("preparing") : t("scanEncodersBtn")}
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
      {list?.length === 0 && t("unavailable")}
      {list?.map((e) => (
        <p key={e.codec + e.name}>
          <code>
            {e.codec} · {e.name}
          </code>
        </p>
      ))}
    </details>
  );
}
