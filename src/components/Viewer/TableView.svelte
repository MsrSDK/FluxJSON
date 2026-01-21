<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
</script>

<div class="viewer table-view">
    {#if appState.processedJson}
        {#if Array.isArray(appState.processedJson) && appState.processedJson.length > 0}
            {@const headers = Array.from(
                new Set(
                    appState.processedJson.flatMap((item) =>
                        item && typeof item === "object"
                            ? Object.keys(item)
                            : [],
                    ),
                ),
            )}
            <div class="table-container">
                <table>
                    <thead>
                        <tr>
                            <th>#</th>
                            {#each headers as header}
                                <th>{header}</th>
                            {/each}
                        </tr>
                    </thead>
                    <tbody>
                        {#each appState.processedJson as item, i}
                            <tr>
                                <td class="index">{i + 1}</td>
                                {#each headers as header}
                                    <td>
                                        {#if item && typeof item === "object" && header in item}
                                            {@const val = item[header]}
                                            {#if typeof val === "object" && val !== null}
                                                <span class="muted">Object</span
                                                >
                                            {:else}
                                                {String(val)}
                                            {/if}
                                        {:else}
                                            <span class="muted">-</span>
                                        {/if}
                                    </td>
                                {/each}
                            </tr>
                        {/each}
                    </tbody>
                </table>
            </div>
        {:else if typeof appState.processedJson === "object" && appState.processedJson !== null}
            <div class="table-container">
                <table>
                    <thead>
                        <tr>
                            <th>Key</th>
                            <th>Value</th>
                        </tr>
                    </thead>
                    <tbody>
                        {#each Object.entries(appState.processedJson) as [key, value]}
                            <tr>
                                <td>{key}</td>
                                <td>
                                    {#if typeof value === "object" && value !== null}
                                        <span class="muted"
                                            >{JSON.stringify(value)}</span
                                        >
                                    {:else}
                                        {String(value)}
                                    {/if}
                                </td>
                            </tr>
                        {/each}
                    </tbody>
                </table>
            </div>
        {:else}
            <div class="simple-value">
                {String(appState.processedJson)}
            </div>
        {/if}
    {:else}
        <div class="empty">No data to display</div>
    {/if}
</div>

<style>
    .viewer {
        flex: 1;
        overflow: auto;
        padding: 0; /* padding is handled by container */
        background-color: var(--bg-primary);
    }

    .table-container {
        min-width: 100%;
        display: inline-block; /* Allow horizontal scroll */
    }

    table {
        border-collapse: collapse;
        width: 100%;
        font-size: 13px;
        font-family: "Cascadia Code", monospace;
    }

    th,
    td {
        border: 1px solid var(--border);
        padding: 6px 10px;
        text-align: left;
        white-space: nowrap;
        max-width: 300px;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    th {
        background-color: var(--bg-tertiary);
        color: var(--text-primary);
        font-weight: bold;
        position: sticky;
        top: 0;
        z-index: 10;
    }

    td {
        color: var(--text-primary);
    }

    tr:nth-child(even) {
        background-color: rgba(255, 255, 255, 0.03);
    }

    tr:hover {
        background-color: rgba(255, 255, 255, 0.05);
    }

    .index {
        background-color: var(--bg-tertiary);
        color: var(--text-muted);
        text-align: right;
        width: 40px;
        position: sticky;
        left: 0;
        z-index: 5;
    }

    .muted {
        color: var(--text-muted);
        font-style: italic;
    }

    .simple-value {
        padding: 20px;
        font-size: 14px;
    }

    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
