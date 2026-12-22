import { ProcessTable } from "./ProcessTable";

import type { SystemStats } from "../../types";
import type { Translator } from "../../i18n";

interface PcProcessListProps {
  pcStats: SystemStats | null;
  onClose: (target: { pid: number; name: string }) => void;
  t: Translator;
}

/** Host processes owned by the current user, largest first. */
export function PcProcessList({ pcStats, onClose, t }: PcProcessListProps) {
  return (
    <section className="stack">
      <h3>{t("processesByMemory")}</h3> <p className="process-note">{t("processNote")}</p>
      <ProcessTable rows={pcStats?.processes ?? []} t={t} onClose={onClose} />
    </section>
  );
}
