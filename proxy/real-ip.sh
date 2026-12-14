#!/bin/sh
# Runs from /docker-entrypoint.d before Nginx starts. Behind the HTTPS ingress,
# every connection comes from the ingress (or the Docker gateway in front of the
# published port): without this, rate limits and logs would treat all clients as
# one. X-Forwarded-For and X-Forwarded-Proto are honoured only when the connection
# itself comes from an address listed in TRUSTED_PROXIES (space-separated CIDRs);
# an empty list ignores both headers, so a client cannot spoof its address.
set -eu
conf=/etc/nginx/conf.d/00-real-ip.conf
trusted=''
for cidr in ${TRUSTED_PROXIES:-}; do
    case "$cidr" in
        *[!0-9A-Fa-f:./]* | '')
            echo "real-ip.sh: invalid TRUSTED_PROXIES entry: $cidr" >&2
            exit 1
            ;;
    esac
    trusted="$trusted    $cidr 1;
"
done
{
    echo '# Generated at container start from TRUSTED_PROXIES by real-ip.sh.'
    # shellcheck disable=SC2016 # Nginx variables, not shell expansions.
    printf 'geo $realip_remote_addr $from_trusted_proxy {\n    default 0;\n%s}\n' "$trusted"
    if [ -n "$trusted" ]; then
        for cidr in $TRUSTED_PROXIES; do
            echo "set_real_ip_from $cidr;"
        done
        echo 'real_ip_header X-Forwarded-For;'
        # Skip every trusted hop from the right: the client is the last untrusted one.
        echo 'real_ip_recursive on;'
    fi
} > "$conf"
