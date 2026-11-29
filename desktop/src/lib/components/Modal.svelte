<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    onclose: () => void;
    children: Snippet;
    danger?: boolean;
  }

  let { title, onclose, children, danger = false }: Props = $props();
  let dialog: HTMLDialogElement | undefined = $state();

  $effect(() => {
    dialog?.showModal();
  });
</script>

<dialog
  bind:this={dialog}
  class:danger
  aria-labelledby="modal-title"
  oncancel={(event) => {
    event.preventDefault();
    onclose();
  }}
>
  <h2 id="modal-title">{title}</h2>
  {@render children()}
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 48px));
    max-height: calc(100vh - 48px);
    overflow: auto;
    padding: var(--space-lg);
    border-radius: var(--radius-xl);
    border: var(--border-width) solid var(--color-border-active);
    box-shadow: var(--shadow-float);
    background: var(--color-surface);
    color: var(--color-text-primary);
  }

  dialog.danger {
    border-color: var(--color-danger);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 60%);
  }

  h2 {
    margin: 0 0 var(--space-md);
    font-family: var(--font-display);
    text-transform: none;
    letter-spacing: -0.01em;
    color: var(--color-text-primary);
    font-size: var(--type-title-size);
    line-height: var(--type-title-line-height);
    font-weight: var(--type-title-weight);
  }
</style>
