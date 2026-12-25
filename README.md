# blink-api

## prerequisites

- Rust (stable)
- Docker
- AWS CLI

## quick start

```sh
source scripts/dev-minio.sh   # start MinIO, create the bucket, export env vars
cargo run                     # serves on port 8080
curl -i localhost:8080/healthz
```

## what `dev-minio.sh` does

1. Exports the env vars below. Any of them can be overridden beforehand, e.g. `S3_BUCKET=test source scripts/dev-minio.sh`.
2. Starts the `minio` container, or creates it on first run.
3. Waits up to 15s for MinIO's health check to pass.
4. Creates the bucket if it doesn't exist yet.

## env vars

| var | default | used by |
| --- | --- | --- |
| `AWS_ACCESS_KEY_ID` | `devuser` | SDK + MinIO root user |
| `AWS_SECRET_ACCESS_KEY` | `devpassword123` | SDK + MinIO root password |
| `AWS_REGION` | `us-east-1` | SDK (required for signing, even on MinIO) |
| `S3_BUCKET` | `blink-dev` | app (required) |
| `S3_ENDPOINT` | `http://localhost:9000` | app (optional: leave unset for real AWS S3) |
| `MINIO_CONTAINER` | `minio` | script only: container name |

The MinIO console is at http://localhost:9001.

## stop / reset

```sh
docker stop minio                                  # stop; data is kept
docker rm -f minio && docker volume rm minio-data  # wipe everything, including all objects
```

## endpoints

| method | path | |
| --- | --- | --- |
| `GET` | `/` | returns the bucket name (wiring check) |
| `GET` | `/healthz` | `200` if the bucket is reachable, `503` if not |
