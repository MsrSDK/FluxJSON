<script lang="ts">
    import { appState } from "../../stores/appState.svelte";

    let step = $derived(
        appState.selectedStepIndex !== null
            ? appState.pipelineSteps[appState.selectedStepIndex]
            : null,
    );

    function updateParam(key: string, value: any) {
        if (appState.selectedStepIndex === null || !step) return;

        const newStep = {
            ...step,
            params: { ...step.params, [key]: value },
        };
        appState.updateStep(appState.selectedStepIndex, newStep);
    }
</script>

<div class="step-config">
    {#if step}
        <div class="config-header">
            {step.type} Configuration
        </div>

        <div class="form">
            {#if step.type === "SelectPath"}
                <div class="field">
                    <label for="path">Path</label>
                    <input
                        id="path"
                        type="text"
                        value={step.params.path}
                        oninput={(e) =>
                            updateParam(
                                "path",
                                (e.target as HTMLInputElement).value,
                            )}
                        placeholder="e.g. data.users.0"
                    />
                </div>
            {/if}

            <!-- TODO: Add forms for other step types -->
            <p class="todo">Form for {step.type} is TBD</p>
        </div>
    {:else}
        <div class="no-selection">Select a step to configure</div>
    {/if}
</div>

<style>
    .step-config {
        padding: 12px;
    }

    .config-header {
        font-size: 13px;
        font-weight: bold;
        margin-bottom: 16px;
        color: var(--text-primary);
    }

    .no-selection {
        text-align: center;
        padding-top: 40px;
        color: var(--text-muted);
        font-size: 12px;
    }

    .field {
        margin-bottom: 12px;
    }

    label {
        display: block;
        font-size: 11px;
        color: var(--text-muted);
        margin-bottom: 4px;
    }

    input {
        width: 100%;
        background-color: var(--bg-primary);
        border: 1px solid var(--border);
        color: var(--text-primary);
        padding: 4px 8px;
        font-size: 12px;
    }

    input:focus {
        border-color: var(--accent);
        outline: none;
    }

    .todo {
        font-size: 10px;
        color: var(--text-muted);
        font-style: italic;
    }
</style>
