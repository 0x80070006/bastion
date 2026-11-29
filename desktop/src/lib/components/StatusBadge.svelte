<script lang="ts">
  interface Props {
    /** Semantic tone: ok, warn (alert), crit (critical) or off (inactive). */
    tone: "ok" | "warn" | "crit" | "off";
    label: string;
  }

  let { tone, label }: Props = $props();
</script>

<span class={`badge ${tone}`}>
  <span class="led" aria-hidden="true"></span>
  {label}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    padding: 2px 10px 2px 8px;
    border-radius: 99px;
    background: color-mix(in srgb, var(--color-inactive) 16%, var(--color-surface));
    font-family: var(--font-sans);
    font-size: var(--type-caption-size);
    line-height: var(--type-caption-line-height);
    font-weight: 500;
    color: var(--color-text-secondary);
  }

  .led {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--color-inactive);
  }

  .ok .led {
    background: var(--color-success);
  }

  .warn .led {
    background: var(--color-warning);
  }

  .crit .led {
    background: var(--color-danger);
  }

  .ok {
    color: var(--color-text-primary);
    background: color-mix(in srgb, var(--color-success) 14%, var(--color-surface));
  }

  .warn {
    color: var(--color-text-primary);
    background: color-mix(in srgb, var(--color-warning) 14%, var(--color-surface));
  }

  .crit {
    color: var(--color-text-primary);
    background: color-mix(in srgb, var(--color-danger) 14%, var(--color-surface));
  }
</style>
