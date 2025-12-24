#!/bin/sh
podman run \
	--init \
	--rm \
	-ti \
	--network none \
	-v .:/pwd \
	maybetree-dmcnv dmcnv "$@"

#alias dk='DOCKER_HOST=unix://${XDG_RUNTIME_DIR}/docker.sock docker'
#
#dk run \
#	--init \
#	--rm \
#	-ti \
#	--network none \
#	-v .:/pwd \
#	drukarka-iglowa-release "$@"

