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
     echo "---------------------------------------"
     #xmldiff --check "${file}" "${file%.fet}_x.xml"
     xmldiff --check "${file}" "_out.fet"
     if [ $? -ne 0 ]; then
       echo "***!!!*** last item failed"
       #exit 1
     fi
     echo "======================================="
     echo ""
  fi
done
