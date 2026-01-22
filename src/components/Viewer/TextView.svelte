<script lang="ts">
    import { appState } from "../../stores/appState.svelte";

    interface Props {
        data?: any;
    }
    let { data = appState.processedJson }: Props = $props();

    let copyStatus = $state("Copy");

    // シンタックスハイライト用のパースロジック
    function highlightJson(json: any): string[] {
        if (!json) return [];
        const str = JSON.stringify(json, null, 2);

        // 正規表現でトークン化し、クラス付きスパンで囲む
        // 1. キー: "key":
        // 2. 文字列値: "value"
        // 3. 数値/真偽値/null: 123, true, false, null
        const highlighted = str.replace(
            /("(\\u[a-zA-Z0-9]{4}|\\[^u]|[^\\"])*"(\s*:)?|\b(true|false|null)\b|-?\d+(?:\.\d*)?(?:[eE][+\-]?\d+)?)/g,
            (match) => {
                let cls = "value-number";
                if (/^"/.test(match)) {
                    if (/:$/.test(match)) {
                        cls = "key";
                        // キー名のみをスキャン対象にするため末尾のコロンを除く
                        return `<span class="${cls}">${match.slice(0, -1)}</span>:`;
                    } else {
                        cls = "value-string";
                    }
                } else if (/true|false/.test(match)) {
                    cls = "value-boolean";
                } else if (/null/.test(match)) {
                    cls = "value-null";
                }
                return `<span class="${cls}">${match}</span>`;
            },
        );

        return highlighted.split("\n");
    }

    async function handleCopy() {
        if (!data) return;
        try {
            await navigator.clipboard.writeText(JSON.stringify(data, null, 2));
            copyStatus = "Copied!";
            setTimeout(() => {
                copyStatus = "Copy";
            }, 2000);
        } catch (err) {
            console.error("Failed to copy:", err);
            copyStatus = "Error";
        }
    }

    let highlightedLines = $derived(highlightJson(data));
</script>

<div class="viewer text-view">
    {#if data}
        <div class="toolbar">
            <button
                class="copy-btn"
                onclick={handleCopy}
                title="Copy to clipboard"
            >
                <span class="icon"
                    >{copyStatus === "Copied!" ? "✅" : "📋"}</span
                >
                {copyStatus}
            </button>
        </div>
        <div class="editor-container">
            <div class="line-numbers">
                {#each highlightedLines as _, i}
                    <div class="line-num">{i + 1}</div>
                {/each}
            </div>
            <div class="code-content">
                {#each highlightedLines as line}
                    <div class="code-line">{@html line || " "}</div>
                {/each}
            </div>
        </div>
    {:else}
        <div class="empty">No data to display</div>
    {/if}
</div>

<style>
    .viewer {
        flex: 1;
        overflow: auto;
        background-color: #1e1e1e; /* VSCode Dark base */
        color: #d4d4d4;
        font-family: "Cascadia Code", "Fira Code", "Consolas", monospace;
        font-size: 13px;
        line-height: 1.6;
        position: relative;
    }

    .toolbar {
        position: sticky;
        top: 8px;
        right: 24px;
        display: flex;
        justify-content: flex-end;
        pointer-events: none; /* 下の要素のスクロールを阻害しない */
        z-index: 100;
        margin-bottom: -32px;
    }

    .copy-btn {
        pointer-events: auto;
        background-color: var(--bg-tertiary);
        border: 1px solid var(--border);
        color: var(--text-primary);
        padding: 4px 10px;
        font-size: 11px;
        border-radius: 4px;
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 6px;
        transition: all 0.2s;
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
    }

    .copy-btn:hover {
        background-color: var(--border);
        transform: translateY(-1px);
    }

    .editor-container {
        display: flex;
        min-height: 100%;
        padding-top: 16px;
    }

    .line-numbers {
        padding: 0 12px;
        text-align: right;
        color: #858585;
        background-color: #1e1e1e;
        border-right: 1px solid #333;
        user-select: none;
        min-width: 40px;
    }

    .line-num {
        height: 1.6em;
    }

    .code-content {
        padding: 0 16px;
        white-space: pre;
    }

    .code-line {
        height: 1.6em;
        white-space: pre;
    }

    /* シンタックスハイライトの色定義 (VSCode風) */
    :global(.key) {
        color: #9cdcfe;
    } /* ライトブルー */
    :global(.value-string) {
        color: #ce9178;
    } /* オレンジ */
    :global(.value-number) {
        color: #b5cea8;
    } /* ライトグリーン */
    :global(.value-boolean) {
        color: #569cd6;
    } /* ブルー */
    :global(.value-null) {
        color: #569cd6;
    } /* ブルー */

    .empty {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 100%;
        color: var(--text-muted);
    }
</style>
