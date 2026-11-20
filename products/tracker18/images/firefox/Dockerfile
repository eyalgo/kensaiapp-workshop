# tracker18-image: tracker18-firefox:e2e
#
# WHY THIS EXISTS
# The Firefox image the end-to-end suite runs in. images/build.sh finds this file by its folder and
# reads the one image-name line above; nothing else names the image.
#
# WHY A PLAIN BASE
# Debian carries no browser, so the Firefox in the built image is always the one this build installs
# from Mozilla's own repository. The base is the one the Chrome definition starts from, pinned by tag
# and by the multi-architecture index digest, with no platform named, so each build is native.
#
# WHY THE PRIORITY PIN
# Debian's own repository also offers a firefox package. Mozilla's instructions pin its origin at
# priority 1000 so the package installed is Mozilla's release build and never the distribution's.
#
# WHY THE SUPPORT TABLE
# Mozilla publishes which geckodriver release supports which Firefox, in a table on its docs site.
# The build takes the highest release whose minimum Firefox is at most the installed major version
# and whose maximum is n/a or at least that version. The slim image's own sed, awk and sort read the
# table, so nothing beyond Debian's signed repository is installed to parse it.
#
# WHY ONE STEP
# The Engine API's default builder and Podman's both accept a plain RUN continued with a backslash,
# and neither needs a syntax line or a heredoc. The step stops at its first failing command, so a
# failed signature, a missing driver or a version mismatch ends the build and the engine never moves
# the image's name.
FROM debian:trixie-20261104-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2

RUN set -eu; \
    architecture="$(dpkg --print-architecture)"; \
    case "$architecture" in \
        amd64) platform=linux64 ;; \
        arm64) platform=linux-aarch64 ;; \
        *) echo "This build can't finish, because it builds only for amd64 and arm64, and it is building for ${architecture}."; exit 1 ;; \
    esac; \
    apt-get update; \
    apt-get install -y --no-install-recommends ca-certificates curl; \
    install -d -m 0755 /etc/apt/keyrings; \
    curl -fsSL https://packages.mozilla.org/apt/repo-signing-key.gpg -o /etc/apt/keyrings/packages.mozilla.org.asc; \
    echo "deb [signed-by=/etc/apt/keyrings/packages.mozilla.org.asc] https://packages.mozilla.org/apt mozilla main" > /etc/apt/sources.list.d/mozilla.list; \
    printf 'Package: *\nPin: origin packages.mozilla.org\nPin-Priority: 1000\n' > /etc/apt/preferences.d/mozilla; \
    apt-get update; \
    apt-get install -y --no-install-recommends firefox; \
    firefox_version="$(dpkg-query -W -f='${Version}' firefox)"; \
    major="${firefox_version%%.*}"; \
    support_url=https://firefox-source-docs.mozilla.org/testing/geckodriver/Support.html; \
    curl -fsSL "$support_url" -o /tmp/support.html \
        || { echo "This build can't finish, because it couldn't read Mozilla's geckodriver support table at ${support_url}."; exit 1; }; \
    awk '/<tr[ >]/ { cells = 0; next } /<td/ { gsub(/<[^>]*>/, ""); gsub(/^[ \t]+|[ \t\r]+$/, ""); cells++; cell[cells] = $0; if (cells == 4 && cell[1] ~ /^[0-9]+\.[0-9]+\.[0-9]+$/) print cell[1], cell[3] + 0, cell[4] }' /tmp/support.html > /tmp/support.rows; \
    [ -s /tmp/support.rows ] \
        || { echo "This build can't finish, because it couldn't read Mozilla's geckodriver support table at ${support_url}."; exit 1; }; \
    geckodriver_version="$(awk -v major="$major" '$2 + 0 <= major + 0 && ($3 == "n/a" || $3 + 0 >= major + 0) { print $1 }' /tmp/support.rows | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)"; \
    [ -n "$geckodriver_version" ] \
        || { echo "This build can't finish, because Mozilla's geckodriver support table at ${support_url} lists no geckodriver release that supports Firefox ${firefox_version}."; exit 1; }; \
    driver_url="https://github.com/mozilla/geckodriver/releases/download/v${geckodriver_version}/geckodriver-v${geckodriver_version}-${platform}.tar.gz"; \
    curl -fsSL "$driver_url" -o /tmp/geckodriver.tar.gz \
        || { echo "This build can't finish, because it couldn't fetch geckodriver ${geckodriver_version} from ${driver_url}. Mozilla's support table names that release as the newest one that supports Firefox ${firefox_version}."; exit 1; }; \
    tar -xzf /tmp/geckodriver.tar.gz -C /usr/local/bin geckodriver; \
    reported="$(geckodriver --version 2>&1 | head -n 1 || true)"; \
    reported_version="$(printf '%s\n' "$reported" | sed -n 's/^geckodriver \([0-9][0-9.]*\).*/\1/p')"; \
    [ -n "$reported_version" ] || reported_version="$reported"; \
    [ "$reported_version" = "$geckodriver_version" ] \
        || { echo "This build can't finish, because the geckodriver it added reports version ${reported_version}, and the release chosen for Firefox ${firefox_version} is ${geckodriver_version}."; exit 1; }; \
    rm -rf /var/lib/apt/lists/* /tmp/support.html /tmp/support.rows /tmp/geckodriver.tar.gz
