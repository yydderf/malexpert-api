#!/bin/sh

export MALEXP_HMAC_KEY=$(openssl rand -base64 32)

exec "$@"
