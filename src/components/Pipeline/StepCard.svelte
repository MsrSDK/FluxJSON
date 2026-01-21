<script lang="ts">
    import type { PipelineStep } from "../../stores/appState.svelte";

    let { step, index, active, onSelect, onDelete } = $props<{
        step: PipelineStep;
        index: number;
        active: boolean;
        onSelect: () => void;
        onDelete: () => void;
    }>();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="step-card" class:active onclick={onSelect}>
    <div class="step-index">{index + 1}</div>
    <div class="step-info">
        <div class="step-type">{step.type}</div>
    </div>
    <button
        class="delete-btn"
        onclick={(e) => {
            e.stopPropagation();
            onDelete();
        }}>×</button
    >
</div>

<style>
    .step-card {
        background-color: var(--bg-tertiary);
        border: 1px solid var(--border);
        border-radius: 4px;
        margin-bottom: 8px;
        display: flex;
        align-items: center;
        padding: 8px;
        cursor: pointer;
        transition: border-color 0.2s;
    }

    .step-card:hover {
        border-color: var(--text-muted);
    }

    .step-card.active {
        border-color: var(--accent);
        background-color: rgba(0, 122, 204, 0.1);
    }

    .step-index {
        width: 20px;
        height: 20px;
        background-color: var(--bg-secondary);
        border-radius: 50%;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 10px;
        margin-right: 10px;
        color: var(--text-muted);
    }

    .step-info {
        flex: 1;
    }

    .step-type {
        font-size: 11px;
        font-weight: bold;
    }

    .delete-btn {
        background: none;
        border: none;
        color: var(--text-muted);
        font-size: 16px;
        padding: 0 4px;
        cursor: pointer;
    }

    .delete-btn:hover {
        color: var(--error);
    }
</style>
