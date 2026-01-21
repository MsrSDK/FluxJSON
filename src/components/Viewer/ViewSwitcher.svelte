<script lang="ts">
    import { appState, type ViewMode } from "../../stores/appState.svelte";

    const modes: { label: string; value: ViewMode }[] = [
        { label: "Tree", value: "tree" },
        { label: "Table", value: "table" },
        { label: "Text", value: "text" },
    ];
</script>

<div class="view-switcher">
    {#each modes as mode}
        <button
            class:active={appState.viewMode === mode.value}
            onclick={() => (appState.viewMode = mode.value)}
        >
            {mode.label}
        </button>
    {/each}
</div>

<style>
    .view-switcher {
        display: flex;
        background-color: var(--bg-secondary);
        border-bottom: 1px solid var(--border);
        padding: 4px 12px 0;
    }

    button {
        background: none;
        border: none;
        color: var(--text-muted);
        padding: 6px 16px;
        font-size: 12px;
        cursor: pointer;
        border-bottom: 2px solid transparent;
        transition: all 0.2s;
    }

    button:hover {
        color: var(--text-primary);
    }

    button.active {
        color: var(--text-primary);
        border-bottom-color: var(--accent);
    }
</style>
