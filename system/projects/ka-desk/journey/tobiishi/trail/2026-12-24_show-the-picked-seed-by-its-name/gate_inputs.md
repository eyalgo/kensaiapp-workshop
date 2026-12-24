## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {"finding": "readable",
         "runners": [{"platform": "linux",
                      "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                                 "anchor": "runs-on: ubuntu-24.04"}}]},
  "decisions": {"override": {"environment": "macos-guest",
                             "source": {"file": "products/ka-desk/docs/nfdr.md",
                                        "anchor": "runs in the macOS guest — `environment: macos-guest`."}},
                "amd64": null},
  "candidates": [
    {"language": "rust", "image": "docker.io/library/rust",
     "image_source": {"root": "core", "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "  `docker.io/library/rust`, at the toolchain `rust-toolchain.toml` names, by the command"}},
    {"language": "typescript", "image": "docker.io/library/node", "tag": "24",
     "image_source": {"root": "core", "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "Start a container from the official Node image, `docker.io/library/node`, tagged with CI's Node"},
     "tag_source": {"file": "products/ka-desk/web/package.json", "anchor": "\"node\": \"24\""}}
  ],
  "guest": null
}
```
