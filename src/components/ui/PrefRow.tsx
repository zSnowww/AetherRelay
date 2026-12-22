import { useId, type ReactNode } from "react";
export function PrefRow({
  title,
  description,
  children,
}: {
  title: ReactNode;
  description: ReactNode;
  children: ReactNode;
}) {
  const id = useId();
  return (
    <div className="pref-row" role="group" aria-labelledby={id}>
      <div>
        <h4 id={id}>{title}</h4>
        {description && <p>{description}</p>}
      </div>
      <div className="pref-row-control">{children}</div>
    </div>
  );
}
