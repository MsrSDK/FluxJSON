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
                        placeholder="e.g. data.users"
                    />
                </div>
            {:else if step.type === "FilterItems"}
                <div class="field">
                    <label for="filter-key">Key</label>
                    <input
                        id="filter-key"
                        type="text"
                        value={step.params.key}
                        oninput={(e) =>
                            updateParam(
                                "key",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="filter-op">Operator</label>
                    <select
                        id="filter-op"
                        value={step.params.op}
                        onchange={(e) =>
                            updateParam(
                                "op",
                                (e.target as HTMLSelectElement).value,
                            )}
                    >
                        <option value="eq">=</option>
                        <option value="neq">!=</option>
                        <option value="gt">&gt;</option>
                        <option value="lt">&lt;</option>
                        <option value="contains">contains</option>
                    </select>
                </div>
                <div class="field">
                    <label for="filter-value">Value (JSON or String)</label>
                    <input
                        id="filter-value"
                        type="text"
                        value={typeof step.params.value === "string"
                            ? step.params.value
                            : JSON.stringify(step.params.value)}
                        oninput={(e) => {
                            const val = (e.target as HTMLInputElement).value;
                            try {
                                // 数値や真偽値、JSONオブジェクトはパースを試みる
                                const parsed = JSON.parse(val);
                                updateParam("value", parsed);
                            } catch {
                                // パースできなければ文字列として扱う
                                updateParam("value", val);
                            }
                        }}
                        placeholder="e.g. 123, true, or simple string"
                    />
                </div>
            {:else if step.type === "KeepKeys"}
                <div class="field">
                    <label for="keep-keys">Keys (comma separated)</label>
                    <input
                        id="keep-keys"
                        type="text"
                        value={step.params.keys.join(", ")}
                        oninput={(e) =>
                            updateParam(
                                "keys",
                                (e.target as HTMLInputElement).value
                                    .split(",")
                                    .map((k) => k.trim())
                                    .filter((k) => k),
                            )}
                    />
                </div>
            {:else if step.type === "RenameKeys"}
                <div class="field">
                    <label for="rename-mapping">Mapping (Key: NewName)</label>
                    <textarea
                        id="rename-mapping"
                        rows="5"
                        value={Object.entries(step.params.mapping)
                            .map(([k, v]) => `${k}: ${v}`)
                            .join("\n")}
                        oninput={(e) => {
                            const mapping: Record<string, string> = {};
                            (e.target as HTMLTextAreaElement).value
                                .split("\n")
                                .forEach((line) => {
                                    const [k, ...rest] = line.split(":");
                                    if (k && rest.length > 0)
                                        mapping[k.trim()] = rest
                                            .join(":")
                                            .trim();
                                });
                            updateParam("mapping", mapping);
                        }}
                    ></textarea>
                </div>
            {:else if step.type === "Flatten"}
                <div class="field">
                    <label for="separator">Separator</label>
                    <input
                        id="separator"
                        type="text"
                        value={step.params.separator || "."}
                        oninput={(e) =>
                            updateParam(
                                "separator",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
            {:else if step.type === "Nest"}
                <div class="field">
                    <label for="nest-key">Nest Under Key</label>
                    <input
                        id="nest-key"
                        type="text"
                        value={step.params.key}
                        oninput={(e) =>
                            updateParam(
                                "key",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="nest-path">Target Keys (comma separated)</label>
                    <input
                        id="nest-path"
                        type="text"
                        value={step.params.path.join(", ")}
                        oninput={(e) =>
                            updateParam(
                                "path",
                                (e.target as HTMLInputElement).value
                                    .split(",")
                                    .map((k) => k.trim())
                                    .filter((k) => k),
                            )}
                    />
                </div>
            {:else if step.type === "ConvertType"}
                <div class="field">
                    <label for="convert-key">Key</label>
                    <input
                        id="convert-key"
                        type="text"
                        value={step.params.key}
                        oninput={(e) =>
                            updateParam(
                                "key",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="target-type">Target Type</label>
                    <select
                        id="target-type"
                        value={step.params.target_type}
                        onchange={(e) =>
                            updateParam(
                                "target_type",
                                (e.target as HTMLSelectElement).value,
                            )}
                    >
                        <option value="string">String</option>
                        <option value="number">Number</option>
                        <option value="boolean">Boolean</option>
                    </select>
                </div>
            {:else if step.type === "FormatDate"}
                <div class="field">
                    <label for="date-key">Key</label>
                    <input
                        id="date-key"
                        type="text"
                        value={step.params.key}
                        oninput={(e) =>
                            updateParam(
                                "key",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="date-fmt">Format (strftime)</label>
                    <input
                        id="date-fmt"
                        type="text"
                        value={step.params.format}
                        oninput={(e) =>
                            updateParam(
                                "format",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
            {:else if step.type === "CombineValues"}
                <div class="field">
                    <label for="combine-dest">Destination Key</label>
                    <input
                        id="combine-dest"
                        type="text"
                        value={step.params.dest_key}
                        oninput={(e) =>
                            updateParam(
                                "dest_key",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="combine-sep">Separator</label>
                    <input
                        id="combine-sep"
                        type="text"
                        value={step.params.separator}
                        oninput={(e) =>
                            updateParam(
                                "separator",
                                (e.target as HTMLInputElement).value,
                            )}
                    />
                </div>
                <div class="field">
                    <label for="combine-keys"
                        >Source Keys (comma separated)</label
                    >
                    <input
                        id="combine-keys"
                        type="text"
                        value={step.params.keys.join(", ")}
                        oninput={(e) =>
                            updateParam(
                                "keys",
                                (e.target as HTMLInputElement).value
                                    .split(",")
                                    .map((k) => k.trim())
                                    .filter((k) => k),
                            )}
                    />
                </div>
            {/if}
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

    input,
    textarea,
    select {
        width: 100%;
        background-color: var(--bg-primary);
        border: 1px solid var(--border);
        color: var(--text-primary);
        padding: 4px 8px;
        font-size: 12px;
        font-family: inherit;
    }

    textarea {
        resize: vertical;
    }

    input:focus,
    textarea:focus,
    select:focus {
        border-color: var(--accent);
        outline: none;
    }
</style>
