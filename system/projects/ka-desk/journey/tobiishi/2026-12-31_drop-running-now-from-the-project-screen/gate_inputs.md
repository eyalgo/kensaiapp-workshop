## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {"finding": "readable",
         "runners": [{"platform": "linux",
                      "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                                 "anchor": "runs-on: ubuntu-24.04"}}]},
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "rust", "image": "docker.io/library/rust", "tag": "1",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "  `docker.io/library/rust`, at tag `1` when the `channel` in `rust-toolchain.toml` is a name, as"},
     "tag_source": {"file": "products/ka-desk/rust-toolchain.toml",
                    "anchor": "channel = \"stable\""}},
    {"language": "typescript", "image": "docker.io/library/node", "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "Start a container from the official Node image, `docker.io/library/node`, tagged with CI's Node"},
     "tag_source": {"file": "products/ka-desk/web/package.json",
                    "anchor": "\"node\": \"24\""}}
  ],
  "guest": null
}
```
