<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { appState, persist } from "../state.svelte";
  import { TOOL_OPTIONS, defaultOptions, type OptionValue } from "../toolOptions";
  import TimestampNow from "./TimestampNow.svelte";
  import { debounce, isImageOutput, type ToolMeta } from "../utils";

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
    if (!tool.requiresInput || input.trim()) run();
  });

  async function run() {
    error = "";
    if (tool.requiresInput && !input.trim()) {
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

{#if specs.length > 0 || !tool.requiresInput}
  <div class="options">
    {#each specs as spec (spec.key)}
      {#if spec.type === "checkbox"}
        <label>
          <input type="checkbox" bind:checked={options[spec.key] as boolean} onchange={run} />
          {spec.label}
        </label>
      {:else if spec.type === "select"}
        <label>
          {spec.label}
          <select bind:value={options[spec.key]} onchange={run}>
            {#each spec.choices as c (c.value)}
              <option value={c.value}>{c.label}</option>
            {/each}
          </select>
        </label>
      {:else if spec.type === "number"}
        <label>
          {spec.label}
          <input
            type="number"
            min={spec.min}
            max={spec.max}
            bind:value={options[spec.key] as number}
            onchange={run}
          />
        </label>
      {/if}
    {/each}
    {#if !tool.requiresInput}
      <button type="button" class="regen" onclick={run}>重新生成</button>
    {/if}
  </div>
{/if}

<div class="panes">
  {#if tool.requiresInput}
    <textarea bind:value={input} oninput={onInput} placeholder="输入"></textarea>
  {/if}
  {#if isImageOutput(output)}
    <div class="image-output">
      <img src={output} alt="生成结果" />
    </div>
  {:else}
    <textarea readonly value={output} placeholder="输出"></textarea>
  {/if}
</div>
{#if error}<p class="error">{error}</p>{/if}

<style>
  header {
    margin-bottom: 12px;
  }
  .options {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 16px;
    margin-bottom: 12px;
    font-size: 13px;
  }
  .options select,
  .options input[type="number"] {
    margin-left: 4px;
    padding: 2px 6px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    font-size: 13px;
  }
  .options input[type="number"] {
    width: 64px;
  }
  .regen {
    padding: 4px 12px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    font-size: 13px;
    cursor: pointer;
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
  .image-output {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: auto;
  }
  .image-output img {
    image-rendering: pixelated;
    background: #fff;
    padding: 8px;
    border-radius: 4px;
  }
  .error {
    color: var(--error);
    margin: 8px 0 0;
    font-size: 13px;
  }
</style>
