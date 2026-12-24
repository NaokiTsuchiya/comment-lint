# syntax=docker/dockerfile:1
# check=skip=JSONArgsRecommended
# A header for the image.

FROM alpine:3.20 AS build # not a comment
ENV COLOR="#fff" NOTE="# not a comment"

# hadolint ignore=DL3018
RUN apk add --no-cache \
    # never drop curl
    curl \
    git # not a comment

# one
# two
# three
RUN <<SCRIPT
# not a comment
make
SCRIPT

COPY <<-TEXT /etc/motd
	# not a comment
	TEXT

# TODO(#3): do not drop
# TODO raise
CMD ["sh", "-c", "echo # not a comment"]
