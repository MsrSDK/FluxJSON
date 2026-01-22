<script lang="ts">
    import { appState } from "../../stores/appState.svelte";

    interface Props {
        onClose: () => void;
    }
    let { onClose }: Props = $props();

    let text = $state("");
    let error = $state<string | null>(null);

    async function handleImport() {
        if (!text.trim()) {
            error = "Please enter some JSON text.";
            return;
        }

        try {
            const json = JSON.parse(text);
            await appState.setJson(json);
            onClose();
        } catch (e: any) {
            error = "Invalid JSON format: " + e.message;
        }
    }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="modal-overlay" onclick={onClose}>
    <div class="modal-content" onclick={(e) => e.stopPropagation()}>
        <div class="modal-header">
            <h3>Paste Raw JSON</h3>
            <button class="close-btn" onclick={onClose}>&times;</button>
        </div>
        <div class="modal-body">
            <textarea
                bind:value={text}
                placeholder={'{"example": "paste your json here..."}'}
                spellcheck="false"
            ></textarea>
            {#if error}
                <div class="error-msg">{error}</div>
            {/if}
        </div>
        <div class="modal-footer">
            <button class="secondary-btn" onclick={onClose}>Cancel</button>
            <button class="primary-btn" onclick={handleImport}
                >Import JSON</button
            >
        </div>
    </div>
</div>

<style>
    .modal-overlay {
        position: fixed;
        top: 0;
        left: 0;
        width: 100%;
        height: 100%;
        background-color: rgba(0, 0, 0, 0.7);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 1000;
    }

    .modal-content {
        background-color: var(--bg-secondary);
        width: 600px;
        max-width: 90%;
        border-radius: 8px;
        border: 1px solid var(--border);
        box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
        display: flex;
        flex-direction: column;
        animation: modal-fade-in 0.2s ease-out;
    }

    @keyframes modal-fade-in {
        from {
            opacity: 0;
            transform: translateY(-20px);
        }
        to {
            opacity: 1;
            transform: translateY(0);
        }
    }

    .modal-header {
        padding: 12px 16px;
        border-bottom: 1px solid var(--border);
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    .modal-header h3 {
        margin: 0;
        font-size: 16px;
        color: var(--text-primary);
    }

    .close-btn {
        background: none;
        border: none;
        color: var(--text-muted);
        font-size: 24px;
        cursor: pointer;
    }

    .modal-body {
        padding: 16px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    textarea {
        width: 100%;
        height: 300px;
        background-color: var(--bg-primary);
        color: var(--text-primary);
        border: 1px solid var(--border);
        border-radius: 4px;
        padding: 12px;
        font-family: "Cascadia Code", "Consolas", monospace;
        font-size: 13px;
        resize: vertical;
        outline: none;
    }

    textarea:focus {
        border-color: var(--accent);
    }

    .error-msg {
        color: var(--error);
        font-size: 12px;
    }

    .modal-footer {
        padding: 12px 16px;
        border-top: 1px solid var(--border);
        display: flex;
        justify-content: flex-end;
        gap: 12px;
    }

    button {
        padding: 6px 16px;
        border-radius: 4px;
        cursor: pointer;
        font-size: 13px;
        transition: all 0.2s;
    }

    .primary-btn {
        background-color: var(--accent);
        color: white;
        border: none;
    }

    .primary-btn:hover {
        opacity: 0.9;
    }

    .secondary-btn {
        background: none;
        border: 1px solid var(--border);
        color: var(--text-primary);
    }

    .secondary-btn:hover {
        background-color: var(--bg-tertiary);
    }
</style>
