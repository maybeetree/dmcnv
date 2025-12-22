#!/bin/sh

set -e

trap "git annex add ./libpdfium.so" SIGINT SIGHUP EXIT

git annex unlock ./libpdfium.so
podman build . --tag maybetree-dmcnv

