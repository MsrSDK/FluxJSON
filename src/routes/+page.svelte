<script lang="ts">
  import { appState } from "../stores/appState.svelte";
  import ViewSwitcher from "../components/Viewer/ViewSwitcher.svelte";
  import TreeView from "../components/Viewer/TreeView.svelte";
  import TableView from "../components/Viewer/TableView.svelte";
  import TextView from "../components/Viewer/TextView.svelte";

  // テスト用のサンプルデータをセット（開発中のみ）
  $effect(() => {
    if (!appState.rawJson) {
      appState.setJson({
        id: 1,
        name: "FluxJSON Project",
        status: "Development",
        features: ["High Performance", "Rust Backend", "Svelte Frontend"],
        stats: {
          performance: 100,
          reliability: 95
        }
      });
    }
  });
</script>

<ViewSwitcher />

{#if appState.viewMode === 'tree'}
  <TreeView />
{:else if appState.viewMode === 'table'}
  <TableView />
{:else if appState.viewMode === 'text'}
  <TextView />
{/if}

<style>
  /* ページ固有のスタイル（必要に応じて） */
</style>
