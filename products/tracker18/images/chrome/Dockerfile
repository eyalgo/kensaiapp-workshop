# tracker18-image: tracker18-chrome:e2e
#
# WHY THIS EXISTS
# The Chrome image the end-to-end suite runs in. images/build.sh finds this file by its folder and
# reads the one image-name line above; nothing else names the image.
#
# WHY A PLAIN BASE
# Debian carries no browser, so the Chrome in the built image is always the one this build installs
# from Google's own repository, never one the base brought along. The base is pinned by tag and by
# the multi-architecture index digest, so an amd64 runtime and an arm64 runtime each take their own
# image under one reference. No platform is named on the line, so each build is native.
#
# WHY ONE STEP
# The Engine API's default builder and Podman's both accept a plain RUN chained with && and
# continued with a backslash, and neither needs a syntax line or a heredoc. The step stops at its
# first failing command, so a failed signature, a missing driver or a version mismatch ends the
# build and the engine never moves the image's name.
FROM debian:trixie-20261104-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2

RUN set -eu; \
    architecture="$(dpkg --print-architecture)"; \
    case "$architecture" in \
        amd64) platform=linux64 ;; \
        arm64) platform=linux-arm64 ;; \
        *) echo "This build can't finish, because it builds only for amd64 and arm64, and it is building for ${architecture}."; exit 1 ;; \
    esac; \
    apt-get update; \
    apt-get install -y --no-install-recommends ca-certificates curl unzip; \
    install -d -m 0755 /etc/apt/keyrings; \
    curl -fsSL https://dl.google.com/linux/linux_signing_key.pub -o /etc/apt/keyrings/google-chrome.asc; \
    echo "deb [signed-by=/etc/apt/keyrings/google-chrome.asc] https://dl.google.com/linux/chrome/deb/ stable main" > /etc/apt/sources.list.d/google-chrome.list; \
    apt-get update; \
    apt-get install -y --no-install-recommends google-chrome-stable; \
    chrome_version="$(dpkg-query -W -f='${Version}' google-chrome-stable)"; \
    chrome_version="${chrome_version%-*}"; \
    driver_url="https://storage.googleapis.com/chrome-for-testing-public/${chrome_version}/${platform}/chromedriver-${platform}.zip"; \
    curl -fsSL "$driver_url" -o /tmp/chromedriver.zip \
        || { echo "This build can't finish, because it couldn't fetch chromedriver ${chrome_version} from ${driver_url}. The installed Chrome is ${chrome_version}, and the build adds only a chromedriver of the same version."; exit 1; }; \
    unzip -q /tmp/chromedriver.zip -d /tmp/chromedriver; \
    install -m 0755 "/tmp/chromedriver/chromedriver-${platform}/chromedriver" /usr/local/bin/chromedriver; \
    reported="$(chromedriver --version 2>&1 || true)"; \
    driver_version="$(printf '%s\n' "$reported" | sed -n 's/^ChromeDriver \([0-9][0-9.]*\).*/\1/p')"; \
    [ -n "$driver_version" ] || driver_version="$reported"; \
    [ "$driver_version" = "$chrome_version" ] \
        || { echo "This build can't finish, because chromedriver reports version ${driver_version} and the installed Chrome is ${chrome_version}. The build adds only a chromedriver of the same version as Chrome."; exit 1; }; \
    rm -rf /var/lib/apt/lists/* /tmp/chromedriver /tmp/chromedriver.zip
