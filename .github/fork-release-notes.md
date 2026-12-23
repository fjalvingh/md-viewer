md-viewer 0.3.22 with the changes of this fork, for 64-bit Linux (x86_64):

- **PlantUML diagrams**: `plantuml` and `puml` blocks are drawn as diagrams, without Java or Graphviz.
- **Softer themes**: Warm Paper, Low Contrast Light and Low Contrast Dark, and a greyer Dark theme.
- **Tables and headings that stand out** by colour.
- An error inside a diagram or formula renderer shows as a message instead of closing the app.

It also has the original project's changes made after 0.3.22; [CHANGELOG.md](https://github.com/fjalvingh/md-viewer/blob/main/CHANGELOG.md) lists them under "Unreleased".

It needs glibc 2.39 or later (Ubuntu 24.04, Fedora 40, Debian 13 or newer). To install:

```bash
tar -xzf md-viewer-fork-v*-linux-x86_64.tar.gz md-viewer
install -Dm755 md-viewer ~/.local/bin/md-viewer
```
