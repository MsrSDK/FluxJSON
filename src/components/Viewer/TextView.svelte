<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
</script>

<div class="viewer text-view">
    {#if appState.processedJson}
        <pre>{JSON.stringify(appState.processedJson, null, 2)}</pre>
    {:else}
        <div class="empty">No data to display</div>
    {/if}
</div>

<style>
    .viewer {
        flex: 1;
        overflow: auto;
        padding: 16px;
        background-color: var(--bg-primary);
    }
    pre {
        margin: 0;
        color: #ce9178; /* Simple color for now */
    }
    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
