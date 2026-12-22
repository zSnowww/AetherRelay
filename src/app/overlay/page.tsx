"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { useLocale } from "../../hooks/useLocale";
import { Save, X } from "lucide-react";
import { desktopApi } from "../../api";
import type { MapperProfile } from "../../types";

export default function MapperOverlayPage() {
  const [profile, setProfile] = useState<MapperProfile | null>(null);
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const { t } = useLocale();
  const [status, setStatus] = useState("");
  const stageRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    void desktopApi
      .mapperListProfiles()
      .then((list) => {
        if (list.length > 0) setProfile(list[0]);
      })
      .catch(() => setStatus(t("desktopOnly")));
  }, [t]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void desktopApi.closeMapperOverlay();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const handlePointerMove = useCallback(
    (e: React.PointerEvent<HTMLDivElement>) => {
      if (!draggingId || !stageRef.current || !profile) return;
      const rect = stageRef.current.getBoundingClientRect();
      const nx = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
      const ny = Math.min(1, Math.max(0, (e.clientY - rect.top) / rect.height));
      setProfile((prev) =>
        prev
          ? {
              ...prev,
              bindings: prev.bindings.map((b) =>
                b.id === draggingId ? { ...b, x: Number(nx.toFixed(3)), y: Number(ny.toFixed(3)) } : b,
              ),
            }
          : prev,
      );
    },
    [draggingId, profile],
  );

  async function handleSave() {
    if (!profile) return;
    try {
      await desktopApi.mapperSaveProfile(profile);
      setStatus(t("nativeProfileSaved", { name: profile.name }));
    } catch (err) {
      setStatus(String(err));
    }
  }

  return (
    <div
      ref={stageRef}
      onPointerMove={handlePointerMove}
      onPointerUp={() => setDraggingId(null)}
      style={{
        position: "relative",
        width: "100vw",
        height: "100vh",
        background: "rgba(17,19,21,.35)",
        overflow: "hidden",
        userSelect: "none",
      }}
    >
      <div
        style={{
          position: "fixed",
          top: 12,
          left: "50%",
          transform: "translateX(-50%)",
          display: "flex",
          alignItems: "center",
          gap: 10,
          padding: "8px 14px",
          borderRadius: 10,
          border: "1px solid var(--border-strong)",
          background: "rgba(17, 17, 20, 0.92)",
          color: "#f4f4f5",
          fontSize: 12,
          zIndex: 10,
        }}
      >
        <span>{status || t("overlayHelp")}</span>
        <button
          type="button"
          className="primary"
          style={{ minHeight: 32, padding: "0 12px" }}
          onClick={() => void handleSave()}
        >
          <Save size={13} aria-hidden="true" />
          {t("nativeSaveProfile")}
        </button>
        <button
          type="button"
          className="secondary"
          style={{ minHeight: 32, padding: "0 10px" }}
          onClick={() => void desktopApi.closeMapperOverlay()}
          aria-label={t("close")}
        >
          <X size={14} aria-hidden="true" />
        </button>
      </div>

      {profile?.bindings.map((b) => (
        <button
          key={b.id}
          type="button"
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            setDraggingId(b.id);
          }}
          style={{
            position: "absolute",
            left: `${b.x * 100}%`,
            top: `${b.y * 100}%`,
            transform: "translate(-50%, -50%)",
            minWidth: b.kind === "joystick" ? 76 : 46,
            height: b.kind === "joystick" ? 76 : 46,
            borderRadius: "999px",
            border: "2px solid var(--lime)",
            background: "var(--lime-soft)",
            color: "#f4f4f5",
            fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
            fontSize: 13,
            fontWeight: 700,
            cursor: "grab",
          }}
          title={`${b.label} (${b.kind})`}
        >
          {b.key}
        </button>
      ))}
    </div>
  );
}
