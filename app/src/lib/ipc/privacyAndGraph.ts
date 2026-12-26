/** Privacy audit log, PII vault, OS keychain, merchant cache, and knowledge graph IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

export interface KnowledgeNodePayload {
  readonly id: string;
  readonly kind: "merchant" | "policy" | "category" | "entity" | "year_rule";
  readonly title: string;
  readonly tax_year: number | null;
  readonly timeless: boolean;
  readonly category: string | null;
  readonly source_ref: string | null;
  readonly body: string;
  readonly relative_path: string;
  readonly links: readonly {
    readonly target_id: string;
    readonly relation: string;
  }[];
}

export interface KnowledgeGraphSnapshotResponse {
  readonly nodes: readonly KnowledgeNodePayload[];
  readonly stats: {
    readonly node_count: number;
    readonly edge_count: number;
    readonly timeless_count: number;
    readonly year_scoped_count: number;
    readonly estimated_tokens_saved: number;
  };
  readonly warnings: readonly {
    readonly kind: "dangling_link" | "year_mismatch";
    readonly from_id: string;
    readonly target_id: string;
    readonly message: string;
  }[];
}

export interface NetworkLogEntryResponse {
  readonly timestamp: string;
  readonly privacy_mode: string;
  readonly provider: string;
  readonly endpoint_host: string;
  readonly bytes_sent: number;
  readonly payload_sha256: string;
}

export interface NetworkAuditSummaryResponse {
  readonly total_bytes_sent: number;
  readonly request_count: number;
  readonly recent_entries: readonly NetworkLogEntryResponse[];
}

export interface CachedMerchantEntryPayload {
  readonly normalized_merchant: string;
  readonly mcc: string | null;
  readonly category: string;
  readonly audit_tier: string;
  readonly source_layer: string;
  readonly updated_at: string;
}

export interface PiiVaultPayload {
  readonly legal_name: string | null;
  readonly ssn_or_itin: string | null;
  readonly ein: string | null;
  readonly street_address: string | null;
  readonly apt_unit: string | null;
  readonly city_state_zip: string | null;
  readonly routing_number: string | null;
  readonly account_number: string | null;
}

export function loadKnowledgeGraph(
  root: string,
  activeTaxYear: number | null,
): Promise<KnowledgeGraphSnapshotResponse> {
  return invoke<KnowledgeGraphSnapshotResponse>("load_knowledge_graph", {
    root,
    activeTaxYear,
  });
}

export function saveKnowledgeNode(
  root: string,
  node: KnowledgeNodePayload,
): Promise<string> {
  return invoke<string>("save_knowledge_node", { root, node });
}

export function getNetworkAuditSummary(
  root: string,
): Promise<NetworkAuditSummaryResponse> {
  return invoke<NetworkAuditSummaryResponse>("get_network_audit_summary", {
    root,
  });
}

export function lookupMerchantCache(
  root: string,
  rawMerchant: string,
): Promise<CachedMerchantEntryPayload | null> {
  return invoke<CachedMerchantEntryPayload | null>("lookup_merchant_cache", {
    root,
    rawMerchant,
  });
}

export async function upsertMerchantCache(
  root: string,
  entry: CachedMerchantEntryPayload,
): Promise<void> {
  await invoke<null>("upsert_merchant_cache", { root, entry });
}

export function savePiiVault(
  root: string,
  vaultData: PiiVaultPayload,
  passphrase: string,
): Promise<string> {
  return invoke<string>("save_pii_vault", { root, vaultData, passphrase });
}

export function loadPiiVault(
  root: string,
  passphrase: string,
): Promise<PiiVaultPayload> {
  return invoke<PiiVaultPayload>("load_pii_vault", { root, passphrase });
}

export async function setProviderApiKey(
  providerId: string,
  secretValue: string,
): Promise<void> {
  await invoke<null>("set_provider_api_key", { providerId, secretValue });
}

export function hasProviderApiKey(providerId: string): Promise<boolean> {
  return invoke<boolean>("has_provider_api_key", { providerId });
}

export interface LocalBridgeStatusResponse {
  readonly enabled: boolean;
  readonly transport_label: string;
  readonly connected_agents_count: number;
  readonly stays_unlocked_until_close: boolean;
}

export async function deleteProviderApiKey(providerId: string): Promise<void> {
  await invoke<null>("delete_provider_api_key", { providerId });
}

export function getLocalAgentBridgeStatus(
  root: string,
): Promise<LocalBridgeStatusResponse> {
  return invoke<LocalBridgeStatusResponse>("get_local_agent_bridge_status", {
    root,
  });
}

export function setLocalAgentBridgeEnabled(
  root: string,
  enabled: boolean,
): Promise<LocalBridgeStatusResponse> {
  return invoke<LocalBridgeStatusResponse>("set_local_agent_bridge_enabled", {
    root,
    enabled,
  });
}
