#!/bin/bash
echo "...Preparing backend"
cd ../backend
cargo build --release


 docker build -f Dockerfile_backend ../ -t vidsbe



docker build -f Dockerfile_frontend . -t vidsfe


--progress=plain --no-cache
