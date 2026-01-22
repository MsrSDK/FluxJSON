import { invoke } from "@tauri-apps/api/core";

// パイプラインステップの型定義
export interface PipelineStep {
    type: string;
    params: any;
}

// ビューモードの型定義
export type ViewMode = 'tree' | 'table' | 'text';

// グローバル状態のクラス定義 (Svelte 5 Runes)
class AppState {
    rawJson = $state<any>(null);
    processedJson = $state<any>(null);
    pipelineSteps = $state<PipelineStep[]>([]);
    viewMode = $state<ViewMode>('tree');
    selectedStepIndex = $state<number | null>(null);
    isProcessing = $state(false);
    error = $state<string | null>(null);

    // JSONをセットし、パイプラインを実行
    async setJson(json: any) {
        this.rawJson = json;
        await this.runPipeline();
    }

    // パイプラインにステップを追加
    async addStep(step: PipelineStep) {
        this.pipelineSteps.push(step);
        this.selectedStepIndex = this.pipelineSteps.length - 1;
        await this.runPipeline();
    }

    // ステップを更新
    async updateStep(index: number, step: PipelineStep) {
        if (index >= 0 && index < this.pipelineSteps.length) {
            this.pipelineSteps[index] = step;
            this.runPipeline();
        }
    }


    // ステップを削除
    async removeStep(index: number) {
        if (index >= 0 && index < this.pipelineSteps.length) {
            this.pipelineSteps.splice(index, 1);
            // Adjust selectedStepIndex if the removed step was selected or before the selected one
            if (this.selectedStepIndex !== null) {
                if (this.selectedStepIndex === index) {
                    this.selectedStepIndex = null; // Removed the selected step
                } else if (this.selectedStepIndex > index) {
                    this.selectedStepIndex--; // Shift selected index if a step before it was removed
                }
            }
        }
        await this.runPipeline();
    }

    // バックエンドのパイプラインを実行
    async runPipeline() {
        if (!this.rawJson) {
            this.processedJson = null;
            return;
        }

        this.isProcessing = true;
        this.error = null;

        try {
            // Tauriコマンドを呼び出し
            const result = await invoke("execute_pipeline", {
                data: this.rawJson,
                steps: this.pipelineSteps
            });
            this.processedJson = result;
        } catch (e: any) {
            this.error = e.toString();
            console.error("Pipeline execution failed:", e);
        } finally {
            this.isProcessing = false;
        }
    }

    // ファイルから読み込み (JSON or CSV)
    async loadFile(path: string) {
        this.isProcessing = true;
        this.error = null;
        try {
            if (path.toLowerCase().endsWith('.csv')) {
                const json = await invoke("import_csv", { path, options: null });
                await this.setJson(json);
            } else {
                const json = await invoke("load_json_file", { path });
                await this.setJson(json);
            }
        } catch (e: any) {
            this.error = e.toString();
            console.error("File loading failed:", e);
        } finally {
            this.isProcessing = false;
        }
    }
    // ファイルへ保存 (JSON or CSV)
    async saveFile(path: string) {
        if (!this.processedJson) return;

        this.isProcessing = true;
        this.error = null;
        try {
            if (path.toLowerCase().endsWith('.csv')) {
                // 配列データである必要がある
                await invoke("export_to_csv", { path, data: this.processedJson });
            } else {
                await invoke("save_json_file", { path, data: this.processedJson });
            }
        } catch (e: any) {
            this.error = e.toString();
            console.error("File saving failed:", e);
        } finally {
            this.isProcessing = false;
        }
    }
}

// 単一のインスタンスをエクスポート
export const appState = new AppState();
