import { useEffect } from "react";
import { CheckCircle2, AlertTriangle, AlertCircle, Info, X } from "lucide-react";
import type { ToastNotification } from "../types";

interface ToastContainerProps {
  toasts: ToastNotification[];
  onDismiss: (id: string) => void;
  ariaLabel?: string;
  dismissLabel?: string;
}

export function ToastContainer({
  toasts,
  onDismiss,
  ariaLabel = "Notifications",
  dismissLabel = "Dismiss notification",
}: ToastContainerProps) {
  return (
    <aside className="toast-viewport" aria-live="polite" aria-label={ariaLabel}>
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} onDismiss={onDismiss} dismissLabel={dismissLabel} />
      ))}
    </aside>
  );
}

function ToastItem({
  toast,
  onDismiss,
  dismissLabel,
}: {
  toast: ToastNotification;
  onDismiss: (id: string) => void;
  dismissLabel: string;
}) {
  const duration = toast.duration ?? 4500;

  useEffect(() => {
    if (duration <= 0) return;
    const timeout = window.setTimeout(() => onDismiss(toast.id), duration);
    return () => window.clearTimeout(timeout);
  }, [duration, onDismiss, toast.id]);

  const IconComponent =
    toast.type === "success"
      ? CheckCircle2
      : toast.type === "error"
        ? AlertCircle
        : toast.type === "warning"
          ? AlertTriangle
          : Info;

  return (
    <div className={`toast-card toast-${toast.type}`} role="status" onClick={() => onDismiss(toast.id)}>
      <div className="toast-icon-wrapper">
        <IconComponent size={17} />
      </div>
      <div className="toast-body">
        <div className="toast-header-row">
          {toast.tag && <span className="toast-tag">{toast.tag}</span>}
          {toast.title && <strong className="toast-title">{toast.title}</strong>}
        </div>
        <p className="toast-message">{toast.message}</p>
      </div>
      <button
        type="button"
        className="toast-close-btn"
        onClick={(e) => {
          e.stopPropagation();
          onDismiss(toast.id);
        }}
        title={dismissLabel}
        aria-label={dismissLabel}
      >
        <X size={13} aria-hidden="true" />
      </button>

      {duration > 0 && (
        <div className="toast-progress-track">
          <div
            className="toast-progress-fill"
            style={{ animation: `toastCountdown ${duration}ms linear forwards` }}
          />
        </div>
      )}
    </div>
  );
}
