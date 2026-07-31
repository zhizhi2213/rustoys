<script lang="ts">
  import { onDestroy } from "svelte";
  import { formatTimestamp } from "../utils";

  let now = $state(Date.now());
  let unit = $state<"s" | "ms">("s");
  let paused = $state(false);
  let copied = $state(false);

  const display = $derived(formatTimestamp(now, unit));

  let timer: ReturnType<typeof setInterval> | undefined = setInterval(tick, 1000);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  function tick() {
    now = Date.now();
  }

  function togglePause() {
    paused = !paused;
    if (paused) {
      clearInterval(timer);
      timer = undefined;
    } else {
      tick();
      timer = setInterval(tick, 1000);
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(display);
      copied = true;
      clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1500);
    } catch {
      // 本地环境剪贴板几乎不会失败，失败时静默忽略
    }
  }

  onDestroy(() => {
    clearInterval(timer);
    clearTimeout(copyTimer);
  });
</script>

<div class="now-bar">
  <span>当前时间戳:</span>
  <span class="value">{display}</span>
  <span class="units">
    <button class:active={unit === "s"} onclick={() => (unit = "s")}>秒</button>
    <button class:active={unit === "ms"} onclick={() => (unit = "ms")}>毫秒</button>
  </span>
  <button onclick={togglePause}>{paused ? "继续" : "暂停"}</button>
  <button onclick={copy}>{copied ? "已复制" : "复制"}</button>
</div>

<style>
  .now-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    font-size: 13px;
  }
  .value {
    font-family: ui-monospace, "SF Mono", monospace;
    min-width: 13ch;
  }
  button {
    font-size: 12px;
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: transparent;
    cursor: pointer;
  }
  .units {
    display: inline-flex;
  }
  .units button {
    border-radius: 0;
  }
  .units button:first-child {
    border-radius: 4px 0 0 4px;
    border-right: none;
  }
  .units button:last-child {
    border-radius: 0 4px 4px 0;
  }
  .units button.active {
    background: var(--border);
  }
</style>
