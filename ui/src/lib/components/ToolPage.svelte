<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { appState, persist } from "../state.svelte";
  import { TOOL_OPTIONS, defaultOptions, type OptionValue } from "../toolOptions";
  import { debounce, type ToolMeta } from "../utils";
  import TimestampNow from "./TimestampNow.svelte";

  let { tool }: { tool: ToolMeta } = $props();

  // App.svelte 用 {#key tool.id} 包裹本组件：切换工具即整组件重建，
  // 因此初始化只需在创建时执行一次，不能用 $effect（会因读取
  // appState.inputs 在每次输入时重跑并重置 options）。
  // svelte-ignore state_referenced_locally -- 初始值即可，切换工具时组件重建
  let options = $state<Record<string, OptionValue>>(defaultOptions(tool.id));
  // svelte-ignore state_referenced_locally -- 同上
  let input = $state(appState.inputs[tool.id] ?? "");
  let output = $state("");
  let error = $state("");

  const specs = $derived(TOOL_OPTIONS[tool.id] ?? []);

  onMount(() => {
    if (input.trim()) run();
  });

  async function run() {
    error = "";
    if (!input.trim()) {
      output = "";
      return;
    }
    try {
      const res = await invoke<{ text: string }>("invoke_tool", {
        toolId: tool.id,
        input: { text: input, options: $state.snapshot(options) },
      });
      output = res.text;
    } catch (e) {
      const err = e as { kind?: string; message?: string };
      error = err.message ?? String(e);
      output = "";
    }
  }

  const debouncedRun = debounce(run, 300);

  function onInput() {
    appState.inputs[tool.id] = input;
    persist();
    debouncedRun();
  }
</script>

<header>
  <h1>{tool.name}</h1>
  <p>{tool.description}</p>
</header>

{#if tool.id === "timestamp"}
  <TimestampNow />
{/if}

{#if specs.length > 0}
  <div class="options">
    {#each specs as spec (spec.key)}
      {#if spec.type === "checkbox"}
        <label>
          <input type="checkbox" bind:checked={options[spec.key] as boolean} onchange={run} />
          {spec.label}
        </label>
      {/if}
    {/each}
  </div>
{/if}

<div class="panes">
  <textarea bind:value={input} oninput={onInput} placeholder="输入"></textarea>
  <textarea readonly value={output} placeholder="输出"></textarea>
</div>
{#if error}<p class="error">{error}</p>{/if}

<style>
  header {
    margin-bottom: 12px;
  }
  .options {
    display: flex;
    gap: 16px;
    margin-bottom: 12px;
    font-size: 13px;
  }
  .panes {
    display: flex;
    gap: 12px;
    flex: 1;
    min-height: 0;
  }
  .panes textarea {
    flex: 1;
    resize: none;
    font-family: ui-monospace, "SF Mono", monospace;
    font-size: 13px;
    padding: 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
  }
  .error {
    color: var(--error);
    margin: 8px 0 0;
    font-size: 13px;
  }
</style>
