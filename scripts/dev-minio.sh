#!/usr/bin/env bash
# dev-only local S3

if ! (return 0 2>/dev/null); then
  echo "Run this with: source $0" >&2
  exit 1
fi

minio_up() {
  export AWS_ACCESS_KEY_ID="${AWS_ACCESS_KEY_ID:-devuser}"
  export AWS_SECRET_ACCESS_KEY="${AWS_SECRET_ACCESS_KEY:-devpassword123}"
  export AWS_REGION="${AWS_REGION:-us-east-1}"
  export S3_ENDPOINT="${S3_ENDPOINT:-http://localhost:9000}"
  export S3_BUCKET="${S3_BUCKET:-blink-dev}"

  local name="${MINIO_CONTAINER:-minio}"
  local image="cgr.dev/chainguard/minio"

  command -v docker >/dev/null || { echo "docker not found" >&2; return 1; }
  command -v aws    >/dev/null || { echo "aws cli not found" >&2; return 1; }

  # container
  if docker container inspect "$name" >/dev/null 2>&1; then
    docker start "$name" >/dev/null || return 1
    echo "minio: started existing container '$name'"
  else
    docker run -d --name "$name" \
      -p 127.0.0.1:9000:9000 -p 127.0.0.1:9001:9001 \
      -e MINIO_ROOT_USER="$AWS_ACCESS_KEY_ID" \
      -e MINIO_ROOT_PASSWORD="$AWS_SECRET_ACCESS_KEY" \
      -v minio-data:/data \
      "$image" server /data --console-address :9001 >/dev/null || return 1
    echo "minio: created container '$name'"
  fi

  # waiting 15 secs for readiness
  local i
  for i in $(seq 1 30); do
    curl -sf "$S3_ENDPOINT/minio/health/live" >/dev/null && break
    sleep 0.5
  done
  if ! curl -sf "$S3_ENDPOINT/minio/health/live" >/dev/null; then
    echo "minio: not ready; check 'docker logs $name'" >&2
    return 1
  fi

  # bucket
  if aws --endpoint-url "$S3_ENDPOINT" s3api head-bucket --bucket "$S3_BUCKET" >/dev/null 2>&1; then
    echo "bucket: s3://$S3_BUCKET exists"
  else
    aws --endpoint-url "$S3_ENDPOINT" s3 mb "s3://$S3_BUCKET" >/dev/null || return 1
    echo "bucket: created s3://$S3_BUCKET"
  fi

  echo "ready: S3_ENDPOINT=$S3_ENDPOINT S3_BUCKET=$S3_BUCKET  (console: http://localhost:9001)"
}

minio_up
unset -f minio_up
