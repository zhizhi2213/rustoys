<script lang="ts">
  import { appState, selectTool } from "../state.svelte";
  import { filterTools } from "../utils";

  let query = $state("");
  let activeIndex = $state(0);
  const results = $derived(filterTools(appState.tools, query));

  function choose(id: string) {
    selectTool(id);
    appState.paletteOpen = false;
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      activeIndex = Math.min(activeIndex + 1, results.length - 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      activeIndex = Math.max(activeIndex - 1, 0);
    } else if (e.key === "Enter" && results[activeIndex]) {
      choose(results[activeIndex].id);
    }
  }

  function autofocus(node: HTMLInputElement) {
    node.focus();
  }
</script>

<div
  class="overlay"
  role="presentation"
  onclick={() => (appState.paletteOpen = false)}
>
  <div class="palette" role="dialog" aria-label="命令面板">
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div onclick={(e) => e.stopPropagation()}>
      <input
        use:autofocus
        placeholder="搜索工具…"
        bind:value={query}
        onkeydown={onKeydown}
        oninput={() => (activeIndex = 0)}
      />
      <ul>
        {#each results as tool, i (tool.id)}
          <li>
            <button class:active={i === activeIndex} onclick={() => choose(tool.id)}>
              <span>{tool.name}</span>
              <span class="desc">{tool.description}</span>
            </button>
          </li>
        {/each}
      </ul>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.3);
    display: flex;
    justify-content: center;
    padding-top: 15vh;
    z-index: 100;
  }
  .palette {
    width: 480px;
    max-height: 50vh;
    background: Canvas;
    border-radius: 10px;
    border: 1px solid var(--border);
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.3);
    overflow: hidden;
    align-self: flex-start;
  }
  input {
    width: 100%;
    box-sizing: border-box;
    padding: 12px 14px;
    border: none;
    border-bottom: 1px solid var(--border);
    font-size: 15px;
    background: transparent;
    outline: none;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 6px;
    max-height: 40vh;
    overflow-y: auto;
  }
  li button {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 8px 10px;
    border: none;
    border-radius: 6px;
    background: transparent;
    font-size: 13px;
    cursor: pointer;
    text-align: left;
  }
  li button:hover {
    background: var(--hover-bg);
  }
  li button.active {
    background: var(--accent);
    color: white;
  }
  .desc {
    opacity: 0.6;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
