#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# For the CI only: cargo starts every test program through this script. On the computers of
# GitHub only the administrator may make buffers with /dev/udmabuf, so the test that needs
# them runs as that. All others run as they always do.
set -euo pipefail
case "$1" in
*/card-*) exec sudo --preserve-env "$@" ;;
*) exec "$@" ;;
esac
