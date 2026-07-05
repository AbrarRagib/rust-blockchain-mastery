# Diagrams

Mermaid diagrams are embedded directly in the chapter and README markdown, so they render on GitHub with no build step. This folder is for **exported** image assets (SVG/PNG) when a static picture is needed — for slides, print, or embedding where Mermaid is unavailable.

To export a Mermaid diagram to SVG locally:

```bash
npx @mermaid-js/mermaid-cli -i diagram.mmd -o diagram.svg
```

Keep source `.mmd` files next to their exports so they stay editable.
