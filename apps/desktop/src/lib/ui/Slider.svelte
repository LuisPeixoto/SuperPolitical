<script lang="ts">
  import { uid } from "./types.ts";

  /** A value inside a range, always with the value written beside its name. `text` is how people read it: "R$ 1.780". */
  interface Props {
    label: string;
    value: number;
    text: string;
    min?: number;
    max?: number;
    step?: number;
    disabled?: boolean;
    oninput?: (value: number) => void;
  }
  let { label, value, text, min = 0, max = 100, step = 1, disabled = false, oninput }: Props = $props();
  const id = uid("slider");
  const share = $derived(max > min ? (value - min) / (max - min) : 0);
</script>

<div class="slider">
  <div class="head">
    <label class="t-base" for={id}>{label}</label>
    <output class="t-base strong numbers" for={id}>{text}</output>
  </div>
  <input
    {id}
    type="range"
    {min}
    {max}
    {step}
    {value}
    {disabled}
    aria-valuetext={text}
    style:--share={share}
    oninput={(event) => oninput?.(event.currentTarget.valueAsNumber)}
  />
</div>

<style>
  .slider {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }

  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .strong {
    font-weight: 600;
    white-space: nowrap;
  }

  input {
    --thumb: 14px;
    --edge: calc(var(--thumb) / 2 + (100% - var(--thumb)) * var(--share));
    width: 100%;
    height: 24px;
    margin: 0;
    background: linear-gradient(to right, var(--you) var(--edge), var(--off) var(--edge)) center / 100% var(--bar)
      no-repeat;
    border-radius: var(--radius-pill);
    appearance: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 24px;
    background: none;
    appearance: none;
  }

  input::-webkit-slider-thumb {
    width: var(--thumb);
    height: var(--thumb);
    margin-top: calc((24px - var(--thumb)) / 2);
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--you);
    appearance: none;
  }

  input:hover:not(:disabled)::-webkit-slider-thumb {
    background: var(--ink);
  }

  input:disabled {
    filter: grayscale(1);
    opacity: 0.55;
    cursor: not-allowed;
  }
</style>
