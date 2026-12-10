# Run code-quality measurement

This product includes a local code-quality measurement command. The command reports source size, function complexity and duplication. For selected Shell source, the command also reports ShellCheck findings. The command also judges each production file against its language's size budget.

## Install the pinned prerequisites

Install the exact runner, analyzer and parser-shell prerequisites listed below. Every analyzer is required. An analyzer that is not installed fails the measurement, and each measurement it would have made is reported as not measured. An incompatible installed version also fails the measurement.

| Prerequisite | Required version or identity | Purpose |
|---|---|---|
| jscpd | 5.4.3 | jscpd |
| lizard | 1.26.1 | lizard |
| node | 26.10.0 | node |
| python | 3.14.5 | python |
| rust-code-analysis | 0.0.25 | rust-code-analysis |
| scc | 4.1.0 | scc |
| shellcheck | 0.12.0 | shellcheck |
| shellmetrics | 0.5.0 | shellmetrics |
| swift | 6.4.2 | swift |

Install prerequisites for Linux x86_64:

```bash
set -euo pipefail
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq curl ca-certificates xz-utils
mkdir -p .quality-tools/bin .quality-tools/downloads
curl -fsSL https://releases.astral.sh/github/python-build-standalone/releases/download/20260510/cpython-3.14.5%2B20260510-x86_64-unknown-linux-gnu-install_only_stripped.tar.gz -o .quality-tools/downloads/python.tar.gz
printf '%s\n' 'dc10977b0db3bef1ee2275107fde6fe9c148135b556fa352e83c6baa67d17ed6  .quality-tools/downloads/python.tar.gz' | sha256sum -c -
mkdir -p .quality-tools/python
tar -xzf .quality-tools/downloads/python.tar.gz -C .quality-tools/python --strip-components=1
export PATH="$PWD/.quality-tools/python/bin:$PWD/.quality-tools/bin:$PATH"
python3 -m pip install --prefix "$PWD/.quality-tools/python" lizard==1.26.1
curl -fsSL https://nodejs.org/dist/v26.10.0/node-v26.10.0-linux-x64.tar.xz -o .quality-tools/downloads/node.tar.xz
printf '%s\n' 'ca70e9e349de048b9522abb3adc05b3bd6f43c5ffd3ec57916c7da292f59f022  .quality-tools/downloads/node.tar.xz' | sha256sum -c -
mkdir -p .quality-tools/node
tar -xJf .quality-tools/downloads/node.tar.xz -C .quality-tools/node --strip-components=1
export PATH="$PWD/.quality-tools/node/bin:$PATH"
node -e 'if (Number(process.versions.node.split(".")[0]) < 18) process.exit(1)'
npm install --prefix .quality-tools/npm --no-audit --no-fund jscpd@5.4.3
node -e 'const p = require("./.quality-tools/npm/package-lock.json").packages; const pins = {"node_modules/jscpd": "sha512-2Ult/j407sgAx4Z8kW4nOB3wfGwvtyKyPN9XE+tbvNEP/QemBN8pijKtG6zC+8nfMuIiiWjNcez7VZo5ZjJRtA==", "node_modules/jscpd-linux-x64-gnu": "sha512-BbL0HypadbjpxNfK/KY4CfpD4sCd2zf9HpFnGwwOjdryjdTG098isft/95BiS/XvZjVT3p6lwLf5ToI97OoqCg=="}; for (const k in pins) { if (!p[k] || p[k].integrity !== pins[k]) { console.error("npm integrity mismatch for " + k); process.exit(1); } }'
export PATH="$PWD/.quality-tools/npm/node_modules/.bin:$PATH"
curl -fsSL https://github.com/boyter/scc/releases/download/v4.1.0/scc_Linux_x86_64.tar.gz -o .quality-tools/downloads/scc.tar.gz
printf '%s\n' 'c7328436d3027f4357d3d7853f7dc3ac2bbcb4ca08f1adad91a27c593884079b  .quality-tools/downloads/scc.tar.gz' | sha256sum -c -
tar -xzf .quality-tools/downloads/scc.tar.gz -C .quality-tools/bin scc
curl -fsSL https://github.com/mozilla/rust-code-analysis/releases/download/v0.0.25/rust-code-analysis-linux-cli-x86_64.tar.gz -o .quality-tools/downloads/rca.tar.gz
printf '%s\n' '9ec2a217b8ff191e02dab5d5f2eee6158b63fd975c532b2c5d67c2e6c7249894  .quality-tools/downloads/rca.tar.gz' | sha256sum -c -
tar -xzf .quality-tools/downloads/rca.tar.gz -C .quality-tools/bin
curl -fsSL https://github.com/koalaman/shellcheck/releases/download/v0.12.0/shellcheck-v0.12.0.linux.x86_64.tar.xz -o .quality-tools/downloads/shellcheck.tar.xz
printf '%s\n' '28827970d4166f58329182a0593f506ea54b40e34f18414ff43392baff9dc754  .quality-tools/downloads/shellcheck.tar.xz' | sha256sum -c -
tar -xJf .quality-tools/downloads/shellcheck.tar.xz -C .quality-tools/downloads
cp .quality-tools/downloads/shellcheck-v0.12.0/shellcheck .quality-tools/bin/shellcheck
curl -fsSL https://raw.githubusercontent.com/shellspec/shellmetrics/b3bfff2af6880443112cdbf2ea449440b30ab9b0/shellmetrics -o .quality-tools/bin/shellmetrics
printf '%s\n' '1aab5caf551811a506f11e569a1c4cf00ddd960d9212428531efb075f45d0a5d  .quality-tools/bin/shellmetrics' | sha256sum -c -
chmod +x .quality-tools/bin/shellmetrics
export CODE_QUALITY_PROFILE=linux-bash-5.2.21

```

From the product checkout, run:

```bash
python3 tools/code_quality.pyz --config code-quality.json --output artifacts/code-quality
```

Analysis runs locally without network access after the prerequisites are installed. No KensaiApp checkout or session is required.

Use the product's scope configuration to select language roots, exclusions and production/test classification. Overlapping roots count each source candidate once.

Run the combined command once for all configured languages and roots.

## Choose whether a file over its size budget fails

This product's `code-quality.json` holds a `size_budget` setting with one of two values:

- `"size_budget": "fail"` — a production file over its size budget fails the measurement, and so does a production file whose size was not measured.
- `"size_budget": "report"` — a production file over its size budget is listed in the summary and does not fail the measurement.

This product was created with `"size_budget": "fail"`. A `code-quality.json` with no `size_budget` setting, or with any other value, is refused before anything is measured.

Test files have no budget, and the test patterns in `code-quality.json` decide which files are test files. The summary's Size budget section states each language's file budget and how a file's lines are counted.

Read the human summary at artifacts/code-quality/summary.md. Use the machine-readable report at artifacts/code-quality/report.json for automated processing.

Exit 0 means the measurement finished and nothing failed it. Function size, complexity, duplication and ShellCheck findings never fail it. A nonzero exit means one of these happened: an analyzer is not installed, a production file is over its size budget where the setting is `"fail"`, a production file's size was not measured where the setting is `"fail"`, the configuration was refused, an installed version is incompatible, an analysis failed, or the report could not be written. The command prints each reason, and the summary lists the size budget's reasons under Size budget.

Invalid per-file tool output is reported as information. Each affected result names the tool, its version, the source location and the defect. Rejected measurements have no numeric value. Where the setting is `"fail"`, invalid size output for a production file leaves that file's size not measured, and that fails the measurement. Output that cannot be parsed or is incomplete for the run still makes the measurement fail.

## Run the same measurement in CI

The generated CI job installs the pinned prerequisites and runs the same measurement command. The job fails when the command exits nonzero, and it uploads the report either way. For another CI runner, use the installation and measurement commands in these instructions.
