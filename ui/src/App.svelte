<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let input = $state("");
  let output = $state("");
  let error = $state("");

  async function format() {
    error = "";
    output = "";
    try {
      const res = await invoke<{ text: string }>("invoke_tool", {
        toolId: "json-format",
        input: { text: input, options: {} },
      });
      output = res.text;
    } catch (e) {
      const err = e as { kind?: string; message?: string };
      error = err.message ?? String(e);
    }
  }
</script>

<main>
  <h1>JSON 格式化</h1>
  <div class="panes">
    <textarea bind:value={input} placeholder="粘贴 JSON"></textarea>
    <textarea readonly value={output} placeholder="输出"></textarea>
  </div>
  <button onclick={format}>格式化</button>
  {#if error}<p class="error">{error}</p>{/if}
</main>
