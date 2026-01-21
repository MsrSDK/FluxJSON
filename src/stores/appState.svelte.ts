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
        this.pipelineSteps[index] = step;
        await this.runPipeline();
    }

    // ステップを削除
    async removeStep(index: number) {
        this.pipelineSteps.splice(index, 1);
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
}

// 単一のインスタンスをエクスポート
export const appState = new AppState();
