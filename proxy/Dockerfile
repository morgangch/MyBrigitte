FROM nginx:1.31.8-alpine
COPY default.conf.template /etc/nginx/templates/default.conf.template
COPY --chmod=0755 real-ip.sh /docker-entrypoint.d/25-real-ip.sh
EXPOSE 80
