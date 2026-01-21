<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
</script>

<div class="viewer table-view">
    {#if appState.processedJson}
        <p>Table View Placeholder</p>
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
    }
    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
