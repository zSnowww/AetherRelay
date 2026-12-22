import { useEffect, useRef } from "react";

export function useDialogFocus(open: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const root = ref.current;
    if (!open || !root) return;
    const previous = document.activeElement;
    const controls = () =>
      Array.from(
        root.querySelectorAll<HTMLElement>(
          "button:enabled,input:enabled,select:enabled,textarea:enabled,a[href],summary,[tabindex='0']",
        ),
      ).filter((node) => node.getClientRects().length);
    root.tabIndex = -1;
    (controls()[0] ?? root).focus();
    function trap(event: KeyboardEvent) {
      if (event.key !== "Tab") return;
      const nodes = controls();
      const first = nodes[0],
        last = nodes[nodes.length - 1];
      if (
        !first ||
        !nodes.includes(document.activeElement as HTMLElement) ||
        document.activeElement === (event.shiftKey ? first : last)
      ) {
        event.preventDefault();
        (event.shiftKey ? last : first)?.focus();
      }
    }
    document.addEventListener("keydown", trap);
    return () => {
      document.removeEventListener("keydown", trap);
      if (previous instanceof HTMLElement) previous.focus();
    };
  }, [open]);
  return ref;
}
