import type { ReactElement } from "react";

import { PRIVACY_OPTIONS } from "../data/onboarding";
import { AI_PROVIDER_OPTIONS } from "../data/workspace";
import { buildPayloadPreview } from "../lib/privacy";
import type { AiProvider, PrivacyMode } from "../types/levi";
import { EncryptedVaultBox } from "./EncryptedVaultBox";
import { LocalMcpCard } from "./LocalMcpCard";
import { ProviderKeychainBox } from "./ProviderKeychainBox";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";

export interface PrivacyModeCardProps {
  readonly mode: PrivacyMode;
  readonly provider: AiProvider;
  readonly workspaceRoot: string;
  readonly onModeChange: (mode: PrivacyMode) => void;
  readonly onProviderChange: (provider: AiProvider) => void;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Configures the outbound privacy firewall mode, encrypted vault, BYO-AI provider, OS Keychain, and Local MCP. */
export function PrivacyModeCard({
  mode,
  provider,
  workspaceRoot,
  onModeChange,
  onProviderChange,
  onBack,
  onNext,
}: PrivacyModeCardProps): ReactElement {
  const activeBadge =
    PRIVACY_OPTIONS.find((privacyOption) => privacyOption.id === mode)?.badge ??
    "Offline";

  return (
    <SectionCard
      id="privacy-heading"
      title="Privacy, AI Model & Local MCP"
      description="SSNs, EINs, emails, phone numbers, street addresses, and bank account or routing numbers are stripped before any optional AI request leaves your device."
    >
      <div className="grid-3">
        {PRIVACY_OPTIONS.map((option) => (
          <button
            key={option.id}
            type="button"
            className={`option${mode === option.id ? " selected" : ""}`}
            onClick={() => {
              onModeChange(option.id);
            }}
          >
            <strong>{option.label}</strong>
            <span className="muted">{option.badge}</span>
          </button>
        ))}
      </div>

      <div className="grid-2">
        <label className="field">
          <span className="muted">Choose your AI provider</span>
          <select
            className="select-full"
            value={provider}
            onChange={(event) => {
              const matchedProvider = AI_PROVIDER_OPTIONS.find(
                (providerOption) => providerOption.id === event.target.value,
              );
              if (matchedProvider) {
                onProviderChange(matchedProvider.id);
              }
            }}
          >
            {AI_PROVIDER_OPTIONS.map((providerOption) => (
              <option key={providerOption.id} value={providerOption.id}>
                {providerOption.label}
              </option>
            ))}
          </select>
          <span className="muted">
            Deduplicating merchants first avoids repeat AI lookups for recurring
            vendors.
          </span>
        </label>

        <div className="preview-box">
          <div className="row-between">
            <span className="muted">Exact outbound payload preview</span>
            <code className="mono-sm">{activeBadge}</code>
          </div>
          <pre className="code-pre">{buildPayloadPreview(mode)}</pre>
        </div>
      </div>

      <EncryptedVaultBox workspaceRoot={workspaceRoot} />
      <ProviderKeychainBox provider={provider} />
      <LocalMcpCard workspaceRoot={workspaceRoot} />

      <StepNavFooter
        backLabel="← Back to Folder"
        nextLabel="Back to Overview →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
