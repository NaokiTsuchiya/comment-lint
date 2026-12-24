#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["httpx"]
# ///
# A header for the module.

"""The docstring is a string. # not a comment"""

import os  # noqa: F401
from typing import Any  # used below

TIMEOUT = 30  # must stay below 60
NAME = "sample"  # name
LIMITS = [1, 2]  # list
DEBUG = False  # flag


# never call this twice:
# the lock is not reentrant
def lock(value: Any) -> str:
    """
    # not a comment
    """
    # one
    # two
    # three
    url = f"http://localhost/{value}#top"
    # TODO(#3): do not drop
    # TODO raise
    return fetch(url)  # type: ignore[no-any-return]


# mypy cannot see the plugin
# type: ignore
def fetch(url):  # pragma: no cover
    return url
