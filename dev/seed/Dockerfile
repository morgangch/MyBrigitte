FROM oven/bun:1.4.5 AS bun
FROM postgres:19
COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
WORKDIR /app
COPY web/src/types/api.ts web/src/types/api.ts
COPY web/tests/fixtures/apiData.ts web/tests/fixtures/apiData.ts
COPY dev/seed/export.ts dev/seed/export.ts
COPY dev/seed/run.sh /usr/local/bin/seed-dev
ENTRYPOINT ["sh", "/usr/local/bin/seed-dev"]
