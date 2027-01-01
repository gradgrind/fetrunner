#!/bin/bash

SCRIPT=$(readlink -f "$0")
BASEDIR=$(dirname "$SCRIPT")
cd $BASEDIR

echo "Testing ..."

count=0
find -H "$( pwd )/_examples" -type f -print0 |
while IFS= read -r -d '' file; do
  if [ "${file: -4}" == ".fet" ]; then
     ((count=count+1))
     echo "${count}: ${file}"
     target/debug/fetreader4 "${file}"
     echo ""
  fi
done
