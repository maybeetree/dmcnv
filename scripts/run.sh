#!/bin/sh
podman run \
	--init \
	--rm \
	-ti \
	--network none \
	-v .:/pwd \
	maybetree-dmcnv "$@"
