#!/bin/sh
# builds the page with the two IWADs linked next to it (for tests)
cd "$(dirname "$0")/../.."; ./make-page.sh >/dev/null && ln -sf ~/spec/iwads/freedoom1.wad ~/spec/iwads/freedoom2.wad dist/
