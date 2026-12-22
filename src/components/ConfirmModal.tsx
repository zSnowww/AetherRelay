import { useDialogFocus } from "../hooks/useDialogFocus";
import { useEffect } from "react";
import { AlertTriangle, AlertCircle, Info, X } from "lucide-react";

interface ConfirmModalProps {
  isOpen: boolean;
  title: string;
  description: string;
  badge?: string;
  badgeType?: "danger" | "warning" | "info" | "success";
  confirmText?: string;
  cancelText?: string;
  isDanger?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmModal({
  isOpen,
  title,
  description,
  badge,
  badgeType = "danger",
  confirmText = "Confirm",
  cancelText = "Cancel",
  isDanger = false,
  onConfirm,
  onCancel,
}: ConfirmModalProps) {
  useEffect(() => {
    if (!isOpen) return;
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onCancel, onConfirm]);

  const focusRoot = useDialogFocus(isOpen);
  if (!isOpen) return null;

  return (
    <div ref={focusRoot} className="modal-backdrop" onClick={onCancel}>
      <div
        className={`confirm-dialog ${isDanger ? "danger-mode" : ""}`}
        onClick={(e) => e.stopPropagation()}
        role="alertdialog"
        aria-modal="true"
      >
        <div className="confirm-dialog-header">
          <div className="confirm-icon-box">
            {isDanger ? (
              <AlertTriangle size={20} />
            ) : badgeType === "warning" ? (
              <AlertCircle size={20} />
            ) : (
              <Info size={20} />
            )}
          </div>
          <div className="confirm-header-content">
            <div className="confirm-title-row">
              <h3>{title}</h3>
              {badge && <span className={`confirm-badge ${badgeType}`}>{badge}</span>}
            </div>
            <p>{description}</p>
          </div>
          <button
            type="button"
            className="modal-close-btn"
            onClick={onCancel}
            title={cancelText}
            aria-label={cancelText}
          >
            <X size={15} aria-hidden="true" />
          </button>
        </div>

        <div className="confirm-dialog-actions">
          <button type="button" className="secondary" onClick={onCancel}>
            {cancelText}
          </button>
          <button type="button" className={`primary ${isDanger ? "danger" : ""}`} onClick={onConfirm}>
            {confirmText}
          </button>
        </div>
      </div>
    </div>
  );
}
