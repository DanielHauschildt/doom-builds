#!/bin/sh
# Builds ./ichor-fast from the committed sources.
set -e
cd "$(dirname "$0")"
export PATH=/opt/blood/bin:$PATH
blood build --release -o ichor-fast
