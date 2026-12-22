import { ProcessTable } from "./ProcessTable";
import { Info, RefreshCw } from "lucide-react";
import type { PhoneProcessInfo } from "../../types";
import type { Translator } from "../../i18n";

interface PhoneProcessTableProps {
  phoneProcesses: PhoneProcessInfo[];
  loading: boolean;
  selectedPackages: Set<string>;
  onToggle: (packageName: string) => void;
  onToggleAll: () => void;
  onClose: (app: PhoneProcessInfo) => void;
  t: Translator;
}

/** Android apps by memory, with selection for the boost and per-app close. */
export function PhoneProcessTable({
  phoneProcesses,
  loading: phoneProcessesLoading,
  selectedPackages,
  onToggle,
  onToggleAll,
  onClose,
  t,
}: PhoneProcessTableProps) {
  const optimizablePhoneProcesses = phoneProcesses.filter((process) => !process.protected);
  const allOptimizableSelected =
    optimizablePhoneProcesses.length > 0 &&
    optimizablePhoneProcesses.every((process) => selectedPackages.has(process.package));

  return (
    <section className="stack">
      <p className="hint">{t("phoneProcessesDesc")}</p>{" "}
      {phoneProcessesLoading ? (
        <div className="memory-status-box empty" style={{ marginTop: 12 }}>
          <RefreshCw size={14} className="spin" />
          <span>{t("calculating")}</span>
        </div>
      ) : phoneProcesses.length === 0 ? (
        <div className="memory-status-box empty" style={{ marginTop: 12 }}>
          <Info size={14} />
          <span>{t("phoneProcessesUnavailable")}</span>
        </div>
      ) : (
        <ProcessTable
          actions={
            <>
              <span>{t("phoneProcessesSelected", { count: selectedPackages.size })}</span>
              {optimizablePhoneProcesses.length > 0 && (
                <button type="button" className="secondary" onClick={onToggleAll}>
                  {t(allOptimizableSelected ? "phoneProcessDeselectAll" : "phoneProcessSelectAll")}
                </button>
              )}
            </>
          }
          rows={phoneProcesses}
          selected={selectedPackages}
          toggle={onToggle}
          onClose={onClose}
          t={t}
        />
      )}
    </section>
  );
}
