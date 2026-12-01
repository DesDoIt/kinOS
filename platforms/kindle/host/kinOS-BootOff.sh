#!/bin/sh
# Name: kinOS: boot OFF
# Author: kinOS
# The Kindle boots straight into the stock interface again. kinOS stays available from the library.
FB=/mnt/us/libkh/bin/fbink
say() { [ -x "$FB" ] && "$FB" -q -y -6 -m "$*" >/dev/null 2>&1; }
# folio.conf / kindle-linux.conf: the hook's names before the rename to kinOS
mntroot rw && rm -f /etc/upstart/kinos.conf /etc/upstart/folio.conf /etc/upstart/kindle-linux.conf; rc=$?
mntroot ro
if [ $rc -eq 0 ]; then say "Boot into kinOS: OFF"; else say "Failed to disable boot"; fi
