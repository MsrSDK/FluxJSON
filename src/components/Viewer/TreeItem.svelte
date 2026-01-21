<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
    import TreeItem from "./TreeItem.svelte";

    let {
        value,
        label = "",
        depth = 0,
    } = $props<{
        value: any;
        label?: string;
        depth?: number;
    }>();

    let isOpen = $state(false);
    let initialized = $state(false);

    $effect(() => {
        if (!initialized) {
            isOpen = depth < 2;
            initialized = true;
        }
    });

    const isObject = (v: any) => v !== null && typeof v === "object";
    const isArray = (v: any) => Array.isArray(v);

    function toggle() {
        if (isObject(value)) {
            isOpen = !isOpen;
        }
    }

    function getType(v: any) {
        if (v === null) return "null";
        if (Array.isArray(v)) return "array";
        return typeof v;
    }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="tree-item" style="padding-left: {depth * 16}px">
    {#if isObject(value)}
        <span class="toggle" class:open={isOpen} onclick={toggle}>
            {isOpen ? "▼" : "▶"}
        </span>
    {:else}
        <span class="spacer"></span>
    {/if}

    {#if label}
        <span class="label">{label}: </span>
    {/if}

    {#if isArray(value)}
        <span class="type-summary" onclick={toggle}>
            Array({value.length}) {isOpen ? "[" : "[...]"}
        </span>
        {#if isOpen}
            <div class="children">
                {#each value as child, i}
                    <TreeItem
                        value={child}
                        label={i.toString()}
                        depth={depth + 1}
                    />
                {/each}
            </div>
            <div class="bracket" style="padding-left: {depth * 16}px">]</div>
        {/if}
    {:else if isObject(value)}
        <span class="type-summary" onclick={toggle}>
            Object {isOpen ? "{" : "{...}"}
        </span>
        {#if isOpen}
            <div class="children">
                {#each Object.entries(value) as [key, val]}
                    <TreeItem value={val} label={key} depth={depth + 1} />
                {/each}
            </div>
            <div class="bracket" style="padding-left: {depth * 16}px">
                {"}"}
            </div>
        {/if}
    {:else}
        <span class="value type-{getType(value)}">
            {JSON.stringify(value)}
        </span>
    {/if}
</div>

<style>
    .tree-item {
        font-family: "Cascadia Code", "Fira Code", "Courier New", monospace;
        font-size: 13px;
        line-height: 1.6;
        white-space: nowrap;
    }

    .toggle {
        display: inline-block;
        width: 16px;
        cursor: pointer;
        color: var(--text-muted);
        font-size: 10px;
        user-select: none;
    }

    .spacer {
        display: inline-block;
        width: 16px;
    }

    .label {
        color: #9cdcfe; /* VSCode key color */
    }

    .type-summary {
        color: var(--text-muted);
        cursor: pointer;
    }

    .value {
        color: var(--text-primary);
    }

    .type-string {
        color: #ce9178;
    }
    .type-number {
        color: #b5cea8;
    }
    .type-boolean {
        color: #569cd6;
    }
    .type-null {
        color: #569cd6;
    }

    .bracket {
        color: var(--text-muted);
    }
</style>
