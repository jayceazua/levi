import type { ReactElement, ReactNode } from "react";

export interface SectionCardProps {
  readonly id: string;
  readonly title: string;
  readonly description?: string | undefined;
  readonly badge?: ReactNode;
  readonly children: ReactNode;
}

/** Shared card shell with accessible heading, optional subtitle, and header slot. */
export function SectionCard({
  id,
  title,
  description,
  badge,
  children,
}: SectionCardProps): ReactElement {
  return (
    <section className="card" aria-labelledby={id}>
      <div className="card-header">
        <div>
          <h2 id={id}>{title}</h2>
          {description !== undefined && <p className="muted">{description}</p>}
        </div>
        {badge}
      </div>
      {children}
    </section>
  );
}
