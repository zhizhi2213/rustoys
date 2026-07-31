<script lang="ts">
  import { onMount } from "svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import ToolPage from "./lib/components/ToolPage.svelte";
  import { appState, loadTools } from "./lib/state.svelte";

  onMount(loadTools);

  const selectedTool = $derived(appState.tools.find((t) => t.id === appState.selectedToolId));
</script>

<div class="layout">
  <Sidebar />
  <section class="content">
    {#if selectedTool}
      {#key selectedTool.id}
        <ToolPage tool={selectedTool} />
      {/key}
    {/if}
  </section>
</div>

<style>
  .layout {
    display: flex;
    height: 100vh;
  }
  .content {
    flex: 1;
    padding: 16px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
</style>
