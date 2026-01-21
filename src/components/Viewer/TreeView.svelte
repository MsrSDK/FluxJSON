<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
    import TreeItem from "./TreeItem.svelte";
</script>

<div class="viewer tree-view">
    {#if appState.processedJson}
        <TreeItem value={appState.processedJson} />
    {:else}
        <div class="empty">No data to display</div>
    {/if}
</div>

<style>
    .viewer {
        flex: 1;
        overflow: auto;
        padding: 16px;
    }
    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
