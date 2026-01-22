<script lang="ts">
    import { open, save } from "@tauri-apps/plugin-dialog";
    import { appState } from "../../stores/appState.svelte";
    import FlowBuilder from "../Pipeline/FlowBuilder.svelte";
    import StepConfig from "../Pipeline/StepConfig.svelte";
    import TreeView from "../Viewer/TreeView.svelte";
    import PasteModal from "../Viewer/PasteModal.svelte";

    interface Props {
        children?: any;
    }
    let { children }: Props = $props();
    let showPasteModal = $state(false);

    async function handleOpenFile() {
        const selected = await open({
            multiple: false,
            filters: [
                { name: "JSON", extensions: ["json"] },
                { name: "CSV", extensions: ["csv"] },
            ],
        });
        if (selected && !Array.isArray(selected)) {
            await appState.loadFile(selected);
        }
    }

    async function handleSaveFile() {
        if (!appState.processedJson) return;

        const path = await save({
            filters: [
                { name: "JSON", extensions: ["json"] },
                { name: "CSV", extensions: ["csv"] },
            ],
        });

        if (path) {
            await appState.saveFile(path);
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
            <button class="open-btn" onclick={() => (showPasteModal = true)}>
                <span class="icon">📋</span> Paste JSON
            </button>
            <button
                class="open-btn"
                onclick={handleSaveFile}
                disabled={!appState.processedJson}
            >
                <span class="icon">💾</span> Save
            </button>
        </div>
    </header>

    <div class="main-content">
        <!-- 左パネル: 元データ (Raw JSON) -->
        <aside class="panel left-panel">
            <div class="panel-header">Raw Data</div>
            <div class="panel-body">
                <TreeView data={appState.rawJson} />
            </div>
        </aside>

        <!-- 中央パネル: 処理結果 (Viewer) -->
        <main class="panel center-panel">
            <div class="viewer-area">
                {@render children?.()}
            </div>
        </main>

        <!-- 右パネル: パイプライン操作 (上下分割) -->
        <aside class="panel right-panel">
            <div class="pipeline-section">
                <div class="panel-header">Pipeline</div>
                <div class="section-body">
                    <FlowBuilder />
                </div>
            </div>

            <div class="config-section">
                <div class="panel-header">Properties</div>
                <div class="section-body">
                    <StepConfig />
                </div>
            </div>
        </aside>
    </div>

    {#if showPasteModal}
        <PasteModal onClose={() => (showPasteModal = false)} />
    {/if}
</div>

<style>
    /* ... (他のスタイルは維持) ... */

    .app-container {
        display: flex;
        flex-direction: column;
        height: 100vh;
        background-color: var(--bg-secondary);
        color: var(--text-primary);
    }

    header {
        height: 48px;
        border-bottom: 1px solid var(--border);
        display: flex;
        align-items: center;
        padding: 0 16px;
        justify-content: space-between;
        background-color: var(--bg-tertiary);
    }

    .main-content {
        flex: 1;
        display: grid;
        grid-template-columns: 300px 1fr 320px; /* 左: 300px, 中: 可変, 右: 320px */
        overflow: hidden;
    }

    .panel {
        display: flex;
        flex-direction: column;
        border-right: 1px solid var(--border);
        background-color: var(--bg-secondary);
        overflow: hidden;
    }

    .panel:last-child {
        border-right: none;
    }

    .left-panel {
        border-right: 1px solid var(--border);
    }

    .center-panel {
        background-color: var(--bg-primary); /* ビューアエリアはメイン背景 */
    }

    .right-panel {
        display: flex;
        flex-direction: column;
    }

    .panel-header {
        padding: 8px 12px;
        font-size: 11px;
        text-transform: uppercase;
        color: var(--text-muted);
        background-color: var(--bg-tertiary);
        border-bottom: 1px solid var(--border);
        font-weight: bold;
        letter-spacing: 0.5px;
    }

    .panel-body {
        flex: 1;
        overflow: auto;
        display: flex;
        flex-direction: column;
    }

    .viewer-area {
        flex: 1;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    /* 右パネルの上下分割 */
    .pipeline-section {
        flex: 3; /* パイプライン一覧を広く */
        display: flex;
        flex-direction: column;
        border-bottom: 1px solid var(--border);
        min-height: 0;
    }

    .config-section {
        flex: 2; /* 設定パネル */
        display: flex;
        flex-direction: column;
        min-height: 0;
    }

    .section-body {
        flex: 1;
        overflow-y: auto;
    }

    .logo {
        font-weight: bold;
        color: var(--accent);
        letter-spacing: 1px;
    }

    .actions {
        display: flex;
        gap: 8px;
        flex-shrink: 0;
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

    .open-btn:disabled {
        opacity: 0.5;
        cursor: not-allowed;
        background-color: var(--bg-tertiary);
        border-color: var(--border);
    }

    .icon {
        font-size: 14px;
    }
</style>
