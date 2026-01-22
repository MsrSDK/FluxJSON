<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
    import TreeItem from "./TreeItem.svelte";

    interface Props {
        data?: any;
    }
    let { data = appState.processedJson }: Props = $props();
</script>

<div class="viewer tree-view">
    {#if data}
        <TreeItem value={data} />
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
