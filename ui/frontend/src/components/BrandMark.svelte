<script>
  // Task 00219 (reader): the app's wordmark, at the top of the **Jobs bar**.
  //
  // The reader took it off the Study Notes bar — *"it should not exist on the study notes"* — and
  // asked for **two sizes**: *"one when the jobs bar is compact and one when even split with study
  // notes (will have more width and therefore larger name)."* Both live in `styles/brand.css`,
  // keyed to the layout mode, because the mode is what sets the bar's width: `split` and
  // `notesNarrow` give the compact 205 px bar, `even` and `notesWide` the wider 273 px one.
  //
  // The art is `ui/logo2.svg`, imported as text so the same file the reader dropped is the file the
  // build ships: there is no second copy of it to drift.
  //
  // Three edits happen before the markup reaches the DOM, and each one is a defect the raw file
  // would cause on this page:
  //
  //   * **The `<style>` block goes.** An inline SVG's `<style>` is document-wide, and this page
  //     already has a `.main` — `<main class="main">`, the chat column (`App.svelte`). Left in,
  //     `.main { fill: … }` would be a rule on the chat column. The two fills are restated scoped,
  //     in `styles/brand.css`, where the palette tokens live.
  //   * **The `<title>` / `<desc>` elements go,** with their `id`s: they would carry duplicate ids
  //     if the mark were ever mounted twice. The accessible name moves to the `<svg>` itself, which
  //     keeps one `role="img"` per instance.
  //   * **The presentation `fill=` attributes stay.** They lose to the stylesheet's class rules, so
  //     the palette wins whenever the CSS is there — and the art still has its own colours if it is
  //     ever rendered without it.
  import logoRaw from '../../../logo2.svg?raw'
  // Task 00220 (reader: *"add a version number to it 0.1"*): the release the mark belongs to, read
  // from the one source — `VERSION` at the repository root — so the number on screen cannot drift
  // from the number the release is tagged with. The mark carries **MAJOR.MINOR**; the file, the two
  // manifests and the git tag carry the full `MAJOR.MINOR.PATCH`.
  import versionRaw from '../../../../VERSION?raw'

  const markup = $derived(
    logoRaw
      .replace(/<style>[\s\S]*?<\/style>\s*/, '')
      .replace(/<title[\s\S]*?<\/title>\s*/, '')
      .replace(/<desc[\s\S]*?<\/desc>\s*/, '')
      .replace(/aria-labelledby="title desc"/, 'aria-label="CRUNCHER"')
  )

  const version = $derived(versionRaw.trim().split('.').slice(0, 2).join('.'))
</script>

<!-- The band is the reserved space: `flex: none` and a height taken from `--brand-band`
     (`styles/brand.css`), so the space is set once, up front, and the job card and the sidebar
     below it keep their geometry. The mark cannot be squeezed by a short viewport. -->
<div class="brand-mark">
  {@html markup}
  <!-- The release, beside the wordmark and centred with it: `MAJOR.MINOR`, off `VERSION`. -->
  <span class="brand-version" title={`Release ${versionRaw.trim()}`}>{version}</span>
</div>