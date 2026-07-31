<script lang="ts">
  import { appState, selectTool } from "../state.svelte";
  import { CATEGORY_LABELS, filterTools, groupByCategory } from "../utils";
  import SettingsPanel from "./SettingsPanel.svelte";

  let query = $state("");
  const groups = $derived(groupByCategory(filterTools(appState.tools, query)));
</script>

<aside>
  <input type="search" placeholder="搜索工具" bind:value={query} />
  <nav>
    {#each groups as [category, tools] (category)}
      <div class="group">
        <h3>{CATEGORY_LABELS[category] ?? category}</h3>
        {#each tools as tool (tool.id)}
          <button
            class="tool"
            class:active={appState.selectedToolId === tool.id}
            onclick={() => selectTool(tool.id)}
          >
            {tool.name}
          </button>
        {/each}
      </div>
    {/each}
  </nav>
  <SettingsPanel />
</aside>

<style>
  aside {
    width: 220px;
    min-width: 220px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    box-sizing: border-box;
    border-right: 1px solid var(--border);
    background: var(--sidebar-bg);
    overflow-y: auto;
  }
  input {
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    font-size: 13px;
  }
  h3 {
    margin: 10px 0 4px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    opacity: 0.6;
  }
  .tool {
    display: block;
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    border: none;
    border-radius: 6px;
    background: transparent;
    font-size: 13px;
    cursor: pointer;
  }
  .tool:hover {
    background: var(--hover-bg);
  }
  .tool.active {
    background: var(--accent);
    color: white;
  }
</style>
