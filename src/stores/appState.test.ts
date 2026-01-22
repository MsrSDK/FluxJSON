import { describe, it, expect, vi, beforeEach } from 'vitest';
import { appState } from './appState.svelte';

// Mock Tauri invoke
vi.mock('@tauri-apps/api/core', () => ({
    invoke: vi.fn(() => Promise.resolve([]))
}));

describe('appState: step management', () => {
    beforeEach(() => {
        // Reset state
        appState.pipelineSteps = [];
        appState.selectedStepIndex = null;
        appState.rawJson = { test: 1 };
    });

    it('should add a step and select it', async () => {
        const step = { type: 'SelectPath', params: { path: '' } };
        await appState.addStep(step);

        expect(appState.pipelineSteps.length).toBe(1);
        expect(appState.pipelineSteps[0]).toEqual(step);
        expect(appState.selectedStepIndex).toBe(0);
    });

    it('should remove a step and clear selection if it was selected', async () => {
        appState.pipelineSteps = [{ type: 'step1', params: {} }];
        appState.selectedStepIndex = 0;

        await appState.removeStep(0);

        expect(appState.pipelineSteps.length).toBe(0);
        expect(appState.selectedStepIndex).toBe(null);
    });

    it('should update selectedStepIndex when a step before it is removed', async () => {
        appState.pipelineSteps = [
            { type: 'step0', params: {} },
            { type: 'step1', params: {} }
        ];
        appState.selectedStepIndex = 1; // step1 selected

        await appState.removeStep(0); // remove step0

        expect(appState.pipelineSteps.length).toBe(1);
        expect(appState.pipelineSteps[0].type).toBe('step1');
        expect(appState.selectedStepIndex).toBe(0); // stepped down to index 0
    });
});
