<script lang="ts">
    import { appState } from "../../stores/appState.svelte";

    interface Props {
        data?: any;
    }
    let { data = appState.processedJson }: Props = $props();

    // 展開状態を管理するSet (パスをキーにする)
    let expandedPaths = $state(new Set<string>());

    function toggleExpand(path: string) {
        if (expandedPaths.has(path)) {
            expandedPaths.delete(path);
        } else {
            expandedPaths.add(path);
        }
        // $state(Set) の場合はミューテーション後に代入し直す必要がある場合があるが
        // ここでは Set インスタンス自体は変えず、再代入でリアクティビティをトリガーする
        expandedPaths = new Set(expandedPaths);
    }

    // 再帰的にレコードを表示用データに変換するヘルパー
    // path: 一意の識別子, depth: インデント用
    function processValue(
        val: any,
        path: string,
        depth: number,
        headers: string[],
    ): any[] {
        const rows: any[] = [];

        // 基本的な1行分を作成
        const currentRow: any = {
            _path: path,
            _depth: depth,
            _isExpandable: false,
            _canExpand: false,
        };

        if (val !== null && typeof val === "object") {
            const isArray = Array.isArray(val);
            const hasNested = isArray
                ? val.length > 0
                : Object.values(val).some(
                      (v) => typeof v === "object" && v !== null,
                  );

            currentRow._isExpandable = hasNested;
            currentRow._canExpand = true;

            // 概要を表示
            headers.forEach((h) => {
                if (h in val) {
                    const subVal = val[h];
                    if (Array.isArray(subVal)) {
                        currentRow[h] = `[Array(${subVal.length})]`;
                    } else if (subVal !== null && typeof subVal === "object") {
                        currentRow[h] = "{Object}";
                    } else {
                        currentRow[h] = subVal;
                    }
                } else {
                    currentRow[h] = "";
                }
            });

            rows.push(currentRow);

            // 展開されている場合、子要素を追加
            if (expandedPaths.has(path) && hasNested) {
                if (isArray) {
                    val.forEach((item, i) => {
                        rows.push(
                            ...processValue(
                                item,
                                `${path}.${i}`,
                                depth + 1,
                                headers,
                            ),
                        );
                    });
                } else {
                    Object.entries(val).forEach(([k, v]) => {
                        if (typeof v === "object" && v !== null) {
                            rows.push(
                                ...processValue(
                                    v,
                                    `${path}.${k}`,
                                    depth + 1,
                                    headers,
                                ),
                            );
                        }
                    });
                }
            }
        } else {
            // プリミティブ値
            currentRow[headers[0] || "value"] = val;
            rows.push(currentRow);
        }

        return rows;
    }

    // 表示データの生成 (リアクティブ)
    let displayRows = $derived.by<{ rows: any[]; headers: string[] }>(() => {
        if (!data) return { rows: [], headers: [] };
        const source = Array.isArray(data) ? data : [data];

        // 全てのキーを再帰的に収集 (ヘッダー用)
        const allKeys = new Set<string>();
        const collectKeysRecursive = (obj: any) => {
            if (obj && typeof obj === "object") {
                if (Array.isArray(obj)) {
                    obj.forEach(collectKeysRecursive);
                } else {
                    Object.keys(obj).forEach((k) => {
                        allKeys.add(k);
                        collectKeysRecursive(obj[k]);
                    });
                }
            }
        };
        source.forEach(collectKeysRecursive);
        const headers = Array.from(allKeys).filter((k) => !k.startsWith("_"));

        const result: any[] = [];
        source.forEach((record, i) => {
            result.push(...processValue(record, `root.${i}`, 0, headers));
        });
        return { rows: result, headers };
    });
</script>

<div class="viewer table-view">
    {#if data}
        <div class="table-container">
            <table>
                <thead>
                    <tr>
                        <th class="sticky-col index-col">#</th>
                        {#each displayRows.headers as header}
                            <th>{header}</th>
                        {/each}
                    </tr>
                </thead>
                <tbody>
                    {#each displayRows.rows as row}
                        <tr
                            class="depth-{row._depth}"
                            class:expanded={expandedPaths.has(row._path)}
                        >
                            <td class="sticky-col index-col">
                                <div
                                    class="cell-content"
                                    style="padding-left: {row._depth * 16}px"
                                >
                                    {#if row._isExpandable}
                                        <button
                                            class="toggle-btn"
                                            onclick={() =>
                                                toggleExpand(row._path)}
                                            aria-label="Toggle details"
                                        >
                                            {expandedPaths.has(row._path)
                                                ? "▼"
                                                : "▶"}
                                        </button>
                                    {/if}
                                    <span class="index-num">
                                        {row._path.split(".").pop()}
                                    </span>
                                </div>
                            </td>
                            {#each displayRows.headers as header}
                                <td
                                    class:nested-indicator={row[header] ===
                                        "{Object}" ||
                                        row[header]?.startsWith?.("[Array")}
                                >
                                    {row[header] ?? ""}
                                </td>
                            {/each}
                        </tr>
                    {/each}
                </tbody>
            </table>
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
    }

    .table-container {
        min-width: 100%;
        display: inline-block;
    }

    table {
        border-collapse: collapse;
        min-width: 100%;
        width: max-content;
        font-size: 13px;
        font-family: "Cascadia Code", "Consolas", monospace;
        border: 1px solid var(--border);
        table-layout: auto;
    }

    th,
    td {
        border: 1px solid var(--border);
        padding: 4px 12px;
        text-align: left;
        white-space: nowrap;
        max-width: 400px;
        overflow: hidden;
        text-overflow: ellipsis;
        height: 32px;
    }

    th {
        background-color: var(--bg-tertiary);
        color: var(--text-primary);
        font-weight: bold;
        position: sticky;
        top: 0;
        z-index: 20;
    }

    .sticky-col {
        position: sticky;
        left: 0;
        z-index: 10;
        background-color: var(--bg-tertiary);
    }

    th.sticky-col {
        z-index: 30;
    }

    .index-col {
        width: 80px;
        min-width: 80px;
        text-align: left;
    }

    .cell-content {
        display: flex;
        align-items: center;
        gap: 4px;
    }

    .toggle-btn {
        background: none;
        border: none;
        color: var(--text-muted);
        cursor: pointer;
        padding: 0;
        font-size: 10px;
        width: 16px;
        height: 16px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 4px;
    }

    .toggle-btn:hover {
        background-color: rgba(255, 255, 255, 0.1);
        color: var(--text-primary);
    }

    .index-num {
        color: var(--text-muted);
        font-size: 11px;
    }

    tr:hover td {
        background-color: rgba(255, 255, 255, 0.08) !important;
    }

    /* 階層に応じた背景色とラインの調整 */
    .depth-0 td {
        background-color: var(--bg-primary);
    }
    .depth-1 td {
        background-color: #21242b;
    }
    .depth-2 td {
        background-color: #242932;
    }
    .depth-3 td {
        background-color: #272e39;
    }
    .depth-4 td {
        background-color: #2a3340;
    }
    .depth-5 td {
        background-color: #2d3847;
    }

    /* Sticky列の背景色 (不透明にする) */
    .depth-0 .sticky-col {
        background-color: var(--bg-tertiary);
    }
    .depth-1 .sticky-col {
        background-color: #252831;
    }
    .depth-2 .sticky-col {
        background-color: #292e38;
    }
    .depth-3 .sticky-col {
        background-color: #2d3440;
    }
    .depth-4 .sticky-col {
        background-color: #313a48;
    }
    .depth-5 .sticky-col {
        background-color: #354050;
    }

    /* インデックス列の左側に階層を示すラインを追加 */
    .index-col::before {
        content: "";
        position: absolute;
        left: 0;
        top: 0;
        bottom: 0;
        width: 3px;
        transition: background-color 0.2s;
    }

    .depth-1 .index-col::before {
        background-color: rgba(var(--accent-rgb), 0.3);
    }
    .depth-2 .index-col::before {
        background-color: rgba(var(--accent-rgb), 0.5);
    }
    .depth-3 .index-col::before {
        background-color: rgba(var(--accent-rgb), 0.7);
    }
    .depth-4 .index-col::before {
        background-color: rgba(var(--accent-rgb), 0.9);
    }
    .depth-5 .index-col::before {
        background-color: var(--accent);
    }

    .nested-indicator {
        color: var(--accent);
        font-style: italic;
        font-size: 11px;
        opacity: 0.8;
    }

    .expanded {
        border-bottom: 1px dashed var(--border);
    }

    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
