<script lang="ts">
    import "../styles/global.css";
    import MainLayout from "../components/Layout/MainLayout.svelte";
    let { children } = $props();
</script>

<MainLayout>
    {@render children()}
</MainLayout>
