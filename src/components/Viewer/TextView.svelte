<script lang="ts">
    import { appState } from "../../stores/appState.svelte";

    function getLines(json: any): string[] {
        if (!json) return [];
        return JSON.stringify(json, null, 2).split("\n");
    }
</script>

<div class="viewer text-view">
    {#if appState.processedJson}
        {@const lines = getLines(appState.processedJson)}
        <div class="editor-container">
            <div class="line-numbers">
                {#each lines as _, i}
                    <div>{i + 1}</div>
                {/each}
            </div>
            <div class="code-content">
                {#each lines as line}
                    <div class="code-line">{line}</div>
                {/each}
            </div>
        </div>
    {:else}
        <div class="empty">No data to display</div>
    {/if}
</div>

<style>
    .viewer {
        flex: 1;
        overflow: auto;
        background-color: var(--bg-primary);
        font-family: "Cascadia Code", "Fira Code", monospace;
        font-size: 13px;
        line-height: 1.5;
    }

    .editor-container {
        display: flex;
        min-height: 100%;
    }

    .line-numbers {
        padding: 16px 16px 16px 0;
        text-align: right;
        color: var(--text-muted);
        background-color: var(--bg-primary);
        border-right: 1px solid var(--border);
        user-select: none;
        min-width: 50px;
    }

    .code-content {
        padding: 16px;
        color: #ce9178; /* JSON string color */
        white-space: pre;
    }

    .code-line {
        min-height: 1.5em; /* 空行対策 */
    }
    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
