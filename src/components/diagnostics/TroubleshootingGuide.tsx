import { useState } from "react";
import { ChevronDown, ChevronUp, HelpCircle } from "lucide-react";
import type { Translator } from "../../i18n";

/** Collapsible three-step guide for isolating the cause of stutter. */
export function TroubleshootingGuide({ t }: { t: Translator }) {
  return (
    <details>
      <summary>{t("guideTitle")}</summary>{" "}
      <div className="guide-steps-content">
        <div className="guide-step">
          <h5>{t("guideStep1Title")}</h5>
          <p>{t("guideStep1Desc")}</p>
        </div>
        <div className="guide-step">
          <h5>{t("guideStep2Title")}</h5>
          <p>{t("guideStep2Desc")}</p>
        </div>
        <div className="guide-step">
          <h5>{t("guideStep3Title")}</h5>
          <p>{t("guideStep3Desc")}</p>
        </div>
      </div>
    </details>
  );
}
