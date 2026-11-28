# blink-api

for development purposes, using minIO to emulate S3.

### running minio:

```
docker run -d --name minio -p 127.0.0.1:9000:9000 -p 127.0.0.1:9001:9001 \
  -e MINIO_ROOT_USER=devuser -e MINIO_ROOT_PASSWORD=devpassword123 \
  -v minio-data:/data cgr.dev/chainguard/minio server /data --console-address :9001
```

afterwards:

```
export AWS_ACCESS_KEY_ID=devuser AWS_SECRET_ACCESS_KEY=devpassword123 AWS_REGION=us-east-1
export S3_ENDPOINT=http://localhost:9000
export S3_BUCKET=blink-dev

aws --endpoint-url $S3_ENDPOINT s3 mb s3://blink-dev

aws --endpoint-url $S3_ENDPOINT s3 ls
```
