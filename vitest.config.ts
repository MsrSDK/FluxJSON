import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';

// process.env.VITEST が型エラーになるのを防ぐため、インラインで型定義を行うか、
// または vite の loadEnv を使うのが本来だが、ここではシンプルにキャストで回避する
const isVitest = (globalThis as any).process?.env?.VITEST;

export default defineConfig({
    plugins: [
        svelte({ hot: !isVitest }) as any,
        svelteTesting() as any
    ],
    test: {
        environment: 'jsdom',
        include: ['src/**/*.test.ts'],
        globals: true,
        css: false,
    },
    resolve: {
        conditions: ['browser']
    }
});
