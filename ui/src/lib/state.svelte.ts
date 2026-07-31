import { invoke } from "@tauri-apps/api/core";
import type { ToolMeta } from "./utils";

const STORAGE_KEY = "rustoys-state";

interface PersistedState {
  selectedToolId: string | null;
  inputs: Record<string, string>;
}

function loadPersisted(): PersistedState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as Partial<PersistedState> | null;
      if (parsed && typeof parsed === "object") {
        return {
          selectedToolId:
            typeof parsed.selectedToolId === "string" ? parsed.selectedToolId : null,
          inputs:
            parsed.inputs && typeof parsed.inputs === "object" && !Array.isArray(parsed.inputs)
              ? (parsed.inputs as Record<string, string>)
              : {},
        };
      }
    }
  } catch {
    // 损坏的持久化状态回退到默认
  }
  return { selectedToolId: null, inputs: {} };
}

const persisted = loadPersisted();

export const appState = $state({
  tools: [] as ToolMeta[],
  selectedToolId: persisted.selectedToolId,
  inputs: persisted.inputs,
  paletteOpen: false,
});

export async function loadTools(): Promise<void> {
  appState.tools = await invoke<ToolMeta[]>("list_tools");
  const valid = appState.tools.some((t) => t.id === appState.selectedToolId);
  if (!valid) {
    appState.selectedToolId = appState.tools[0]?.id ?? null;
  }
}

export function persist(): void {
  localStorage.setItem(
    STORAGE_KEY,
    JSON.stringify({ selectedToolId: appState.selectedToolId, inputs: appState.inputs }),
  );
}

export function selectTool(id: string): void {
  appState.selectedToolId = id;
  persist();
}
