import type { SessionDiagnostics } from "../../types";
import type { Translator } from "../../i18n";

interface PipelineBarProps {
  session: SessionDiagnostics | null;

  t: Translator;
}

/** Encoder, decoder, display backend, duration and warning count. */
export function PipelineBar({ session, t }: PipelineBarProps) {
  return (
    <div className="pipeline-metadata-bar">
      <div className="pipeline-item">
        <span className="item-label">{t("activeEncoderTitle")}:</span>
        <span className="item-val">{session?.metadata.pipeline.encoder || "--"}</span>
      </div>
      <div className="pipeline-item">
        <span className="item-label">{t("activeDecoderTitle")}:</span>
        <span className="item-val">{session?.metadata.pipeline.decoder || "--"}</span>
      </div>
      <div className="pipeline-item">
        <span className="item-label">{t("displayBackendTitle")}:</span>
        <span className="item-val">{session?.metadata.pipeline.displayBackend || "--"}</span>
      </div>
      <div className="pipeline-item">
        <span className="item-label">{t("durationLabel")}:</span>
        <span className="item-val">
          {session?.scrcpy.sessionDurationMs
            ? `${Math.floor(session.scrcpy.sessionDurationMs / 60000)}m ${Math.floor(
                (session.scrcpy.sessionDurationMs % 60000) / 1000,
              )}s`
            : "--"}
        </span>
      </div>
      <div className="pipeline-item">
        <span className="item-label">{t("warningsLabel")}:</span>
        <span className="item-val">{session?.scrcpy.warningCount ?? "--"}</span>
      </div>
    </div>
  );
}
