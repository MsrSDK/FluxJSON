<script lang="ts">
    import { appState } from "../../stores/appState.svelte";
    import StepCard from "./StepCard.svelte";

    const availableSteps = [
        { type: "SelectPath", label: "Select Path" },
        { type: "FilterItems", label: "Filter Items" },
        { type: "KeepKeys", label: "Keep Keys" },
        { type: "RenameKeys", label: "Rename Keys" },
        { type: "Flatten", label: "Flatten" },
        { type: "Nest", label: "Nest" },
        { type: "ConvertType", label: "Convert Type" },
        { type: "FormatDate", label: "Format Date" },
        { type: "CombineValues", label: "Combine Values" },
    ];

    function addStep(type: string) {
        let params = {};
        switch (type) {
            case "SelectPath":
                params = { path: "" };
                break;
            case "FilterItems":
                params = { key: "", value: null, op: "eq" };
                break;
            case "KeepKeys":
                params = { keys: [] };
                break;
            case "RenameKeys":
                params = { mapping: {} };
                break;
            case "Flatten":
                params = { separator: "." };
                break;
            case "Nest":
                params = { key: "", path: [] };
                break;
            case "ConvertType":
                params = { key: "", target_type: "string" };
                break;
            case "FormatDate":
                params = { key: "", format: "%Y-%m-%d" };
                break;
            case "CombineValues":
                params = { keys: [], dest_key: "", separator: " " };
                break;
        }
        appState.addStep({ type, params });
    }
</script>

<div class="flow-builder">
    <div class="step-list">
        {#each appState.pipelineSteps as step, i (step)}
            <div class="step-item">
                <StepCard
                    {step}
                    index={i}
                    active={appState.selectedStepIndex === i}
                    onSelect={() => (appState.selectedStepIndex = i)}
                    onDelete={() => appState.removeStep(i)}
                />
            </div>
        {/each}

        {#if appState.pipelineSteps.length === 0}
            <div class="empty-state">No steps added</div>
        {/if}
    </div>

    <div class="add-step-zone">
        <select
            onchange={(e) => addStep((e.target as HTMLSelectElement).value)}
        >
            <option value="">Add Step...</option>
            {#each availableSteps as s}
                <option value={s.type}>{s.label}</option>
            {/each}
        </select>
    </div>
</div>

<style>
    .flow-builder {
        display: flex;
        flex-direction: column;
        height: 100%;
    }

    .step-list {
        flex: 1;
        overflow-y: auto;
        padding: 8px;
    }

    .empty-state {
        text-align: center;
        padding: 20px;
        color: var(--text-muted);
        font-size: 12px;
    }

    .add-step-zone {
        padding: 12px;
        border-top: 1px solid var(--border);
    }

    select {
        width: 100%;
        background-color: var(--bg-tertiary);
        color: var(--text-primary);
        border: 1px solid var(--border);
        padding: 4px;
        font-size: 12px;
    }

    .step-item {
        margin-bottom: 8px;
    }
</style>
