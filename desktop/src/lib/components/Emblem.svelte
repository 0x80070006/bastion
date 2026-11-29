<script lang="ts">
  // BASTION emblem alone (no wordmark), traced from the brand logo. Colour follows the text colour.
  // With `tile`, draws the Handle app icon: the emblem in ink on a rounded amber square.
  interface Props {
    size?: number;
    label?: string;
    tile?: boolean;
  }

  let { size = 28, label = "", tile = false }: Props = $props();
  const PATH =
    "M45.45,0 L45.71,14.29 L16.62,31.95 L8.57,29.61 L1.56,27.53 L1.3,26.75 Z M54.29,0 L99.22,27.01 L92.21,29.35 L83.38,31.95 L54.29,14.29 Z M0,34.81 L16.1,40.52 L27.79,67.27 L23.38,74.03 L19.74,78.96 Z M100,34.81 L80.26,79.22 L76.88,74.29 L72.47,67.01 L83.9,40.52 Z M49.87,66.23 L66.49,71.69 L75.06,86.75 L50.13,79.22 L24.94,87.01 L33.25,71.95 Z";
</script>

{#if tile}
  <svg
    viewBox="0 0 128 128"
    width={size}
    height={size}
    role={label ? "img" : undefined}
    aria-label={label || undefined}
    aria-hidden={label ? undefined : "true"}
  >
    <rect width="128" height="128" rx="32" fill="var(--color-accent)" />
    <g transform="translate(24 29) scale(0.8)" fill="var(--color-on-accent)">
      <path d={PATH} />
    </g>
  </svg>
{:else}
  <svg
    viewBox="0 0 100 87.01"
    width={size}
    fill="currentColor"
    role={label ? "img" : undefined}
    aria-label={label || undefined}
    aria-hidden={label ? undefined : "true"}
  >
    <path d={PATH} />
  </svg>
{/if}
