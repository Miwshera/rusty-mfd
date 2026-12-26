<script lang="ts">
  // An address as a QR code, drawn here: nothing leaves the computer.
  import qrcode from 'qrcode-generator';

  let { text, label }: { text: string; label: string } = $props();

  /** Empty modules around the code, as the standard asks for. */
  const QUIET = 4;
  const code = $derived.by(() => {
    const qr = qrcode(0, 'M');
    qr.addData(text);
    qr.make();
    const n = qr.getModuleCount();
    let path = '';
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (qr.isDark(y, x)) path += `M${x + QUIET} ${y + QUIET}h1v1h-1z`;
    return { size: n + 2 * QUIET, path };
  });
</script>

<svg viewBox="0 0 {code.size} {code.size}" role="img" aria-label={label} shape-rendering="crispEdges">
  <rect width="100%" height="100%" fill="#fff" />
  <path d={code.path} fill="#000" />
</svg>

<style>
  /* The settings are a flex column: without a fixed size the code shrinks until no camera reads it. */
  svg { display: block; flex: none; align-self: flex-start; width: var(--qr, 240px); max-width: 100%; aspect-ratio: 1; }
</style>
