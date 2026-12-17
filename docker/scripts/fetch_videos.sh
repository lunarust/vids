#!/bin/bash
#===============================================================================
#         FILE: fetch_videos.sh
#       AUTHOR: Celine
# ORGANIZATION: ---
#      VERSION: 0.0.1
#      CREATED: 12-12-2025
#         TODO: Build a UI to see the video?
#               Is it possible to extract a frame with something that changed from the rest?
#          VAR: Variables are fetched from a .videopass file with the following entries:
#               USERNAME=MyGreatUser
#               PASSWORD=MyAwesomePassword
#               IP=192.168.0.1:8080
#===============================================================================

if [ $# -ne 2 ]
then
  echo "
  -------------------
  An error occurred,
  Not enough or incorrect arguments supplied
  Ex: $0 'true|false' 'IP'
  -------------------"
  exit 1
fi

source .videopass
remove=$1
IP=$2
LAST=${IP##*.}

# Check first if the server is up and running
CURL_CMD="curl -s http://${USERNAME}:${PASSWORD}@${IP}:8080"
CURL_MAX_CONNECTION_TIMEOUT="-m 100"

CURL_RETURN_CODE=0
CURL_OUTPUT=`${CURL_CMD} ${CURL_MAX_CONNECTION_TIMEOUT} 2> /dev/null` || CURL_RETURN_CODE=$?
if [ ${CURL_RETURN_CODE} -ne 0 ]; then
    echo "Curl connection failed with return code - ${CURL_RETURN_CODE} - Exiting script"

    exit 1
fi


LTFILES=`curl -s http://${USERNAME}:${PASSWORD}@${IP}:8080/list_videos | jq -Mr '.[] | "\(.path)/\(.name)"'`

for entry in $LTFILES; do
  DIR="$(dirname "${entry}")"
  FILE="$(basename "${entry}")"
  FILENAME="${FILE%.*}"
  if [ -e ${LOCALPATH}/raw/${LAST}/$FILE ]; then
    if [ ${remove} = "true" ]; then
      echo "${entry} for ${IP} > ${LAST} exists, I can remove it from the phone"
      echo " curl --location --request POST http://${IP}/remove${entry} --header 'Content-Type: application/json' --digest -u ${USERNAME}:${PASSWORD} "
      curl --location --request POST "http://${USERNAME}:${PASSWORD}@${IP}:8080/remove${entry}" \
           --header 'Content-Type: application/json' \
           --header "uri: /remove${entry}"
    fi
  else
    echo "${entry} for ${IP} > ${LAST} doesnt exist, must dowload"
    wget -P ${LOCALPATH}/raw/${LAST}/ "http://${USERNAME}:${PASSWORD}@${IP}:8080/v${entry}"
    #ffmpeg -i modet/${LAST}/${FILE} -ss 00:00:07 -frames:v 1 ./modet/${LAST}/${FILENAME}_thumbnail.png
  fi
done

echo "Completed, be polite and say bye, bye now ヾ(^_^)"
