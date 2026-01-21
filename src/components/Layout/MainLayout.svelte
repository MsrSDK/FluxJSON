<script lang="ts">
    import { open } from "@tauri-apps/plugin-dialog";
    import { appState } from "../../stores/appState.svelte";
    import FlowBuilder from "../Pipeline/FlowBuilder.svelte";
    import StepConfig from "../Pipeline/StepConfig.svelte";

    interface Props {
        children?: any;
    }
    let { children } = $props<Props>();

    async function handleOpenFile() {
        const selected = await open({
            multiple: false,
            filters: [
                { name: "JSON", extensions: ["json"] },
                { name: "CSV", extensions: ["csv"] },
            ],
        });
        if (selected && !Array.isArray(selected)) {
            if (selected.endsWith(".csv")) {
                // TODO: CSVの場合は import_csv を呼ぶ必要があるが、一旦JSON読み込みルート
                await appState.loadFile(selected);
            } else {
                await appState.loadFile(selected);
            }
        }
    }
</script>

<div class="app-container">
    <header>
        <div class="logo">FluxJSON</div>
        <div class="actions">
            <button class="open-btn" onclick={handleOpenFile}>
                <span class="icon">📂</span> Open File
            </button>
        </div>
    </header>

    <div class="main-content">
        <aside class="sidebar">
            <div class="panel-header">Pipeline</div>
            <FlowBuilder />
        </aside>

        <main class="viewer-area">
            {@render children?.()}
        </main>

        <aside class="config-panel">
            <div class="panel-header">Properties</div>
            <StepConfig />
        </aside>
    </div>
</div>

<style>
    .logo {
        font-weight: bold;
        color: var(--accent);
        letter-spacing: 1px;
    }

    .open-btn {
        background-color: var(--bg-tertiary);
        border: 1px solid var(--border);
        color: var(--text-primary);
        padding: 4px 10px;
        font-size: 12px;
        border-radius: 4px;
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 6px;
        transition: all 0.2s;
    }

    .open-btn:hover {
        background-color: var(--border);
        border-color: var(--text-muted);
    }

    .icon {
        font-size: 14px;
    }
</style>
