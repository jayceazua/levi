import type { ReactElement } from "react";

import type { AppTab } from "../types/levi";

export interface LandingDownloadProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

interface DownloadLink {
  readonly label: string;
  readonly href: string;
  readonly primary: boolean;
}

interface PlatformDownloadCard {
  readonly name: string;
  readonly badge: string;
  readonly formats: string;
  readonly note: string;
  readonly links: readonly DownloadLink[];
}

const PLATFORM_CARDS: readonly PlatformDownloadCard[] = [
  {
    name: "macOS",
    badge: "Free · .dmg",
    formats: "Apple Silicon (M1–M4) & Intel",
    note: "Native desktop app storing your tax records in any local or iCloud folder.",
    links: [
      {
        label: "Download Apple Silicon",
        href: "/downloads/Levi-macOS-Apple-Silicon.dmg",
        primary: true,
      },
      {
        label: "Intel Mac (.dmg)",
        href: "/downloads/Levi-macOS-Intel.dmg",
        primary: false,
      },
    ],
  },
  {
    name: "Windows",
    badge: "Free · .exe / .msi",
    formats: "Windows 10 / 11 (64-bit)",
    note: "Native desktop app with passphrase-locked local tax ID vault.",
    links: [
      {
        label: "Download Installer (.exe)",
        href: "/downloads/Levi-Windows-Setup.exe",
        primary: true,
      },
      {
        label: "MSI Package (.msi)",
        href: "/downloads/Levi-Windows.msi",
        primary: false,
      },
    ],
  },
  {
    name: "Linux",
    badge: "Free · .deb",
    formats: "Ubuntu / Debian (64-bit)",
    note: "Standalone desktop package built for Ubuntu and Debian setups.",
    links: [
      {
        label: "Download Package (.deb)",
        href: "/downloads/Levi-Linux-amd64.deb",
        primary: true,
      },
    ],
  },
];

/** Self-hosted desktop downloads for macOS, Windows, and Linux plus clean-slate web workspace CTA. */
export function LandingDownload({
  onOpenDemo,
}: LandingDownloadProps): ReactElement {
  const handleOpenDemo = (): void => {
    onOpenDemo("overview");
  };

  return (
    <section
      id="download"
      className="landing-section"
      aria-labelledby="download-heading"
    >
      <div className="landing-section-head centered">
        <span className="landing-rsi-eyebrow">Free Desktop App</span>
        <h2 id="download-heading">
          Download Levi for macOS, Windows, or Linux
        </h2>
        <p>
          Free, private desktop installers hosted directly here with no account
          required. Your documents stay in a folder you own.
        </p>
      </div>

      <div className="download-grid">
        {PLATFORM_CARDS.map((platform) => (
          <article key={platform.name} className="download-card">
            <div className="stack-xs">
              <div className="row-between">
                <h3>{platform.name}</h3>
                <span className="pill">{platform.badge}</span>
              </div>
              <span className="mono-sm muted">{platform.formats}</span>
              <p className="muted">{platform.note}</p>
            </div>
            <div className="download-actions">
              {platform.links.map((link) => (
                <a
                  key={link.href}
                  href={link.href}
                  download
                  className={link.primary ? "btn-primary" : "btn-secondary"}
                >
                  {link.label}
                </a>
              ))}
            </div>
          </article>
        ))}
      </div>

      <p className="download-note muted">
        Early pilot builds are unsigned: on macOS right-click the app and choose
        Open; on Windows click More info → Run anyway.
      </p>

      <div className="landing-cta-row centered">
        <button
          type="button"
          className="btn-secondary landing-btn-lg"
          onClick={handleOpenDemo}
        >
          Or open web workspace →
        </button>
      </div>
    </section>
  );
}
