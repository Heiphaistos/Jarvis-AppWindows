"""Fichiers de secrets chiffrés au repos (clés d'API, comptes connectés, jeton Gmail).

Windows : DPAPI (portée utilisateur) via ctypes, sans dépendance. Autres systèmes (version
hébergée) : contenu inchangé, le fichier reste en droits 600. Un ancien fichier en clair
est relu tel quel puis rechiffré à la prochaine écriture.
"""
from __future__ import annotations

import base64
import hashlib
import os
import sys
import shutil
from pathlib import Path

_PREFIX = "JARVIS-DPAPI1:"


if sys.platform == "win32":
    import ctypes
    from ctypes import wintypes

    class _Blob(ctypes.Structure):
        _fields_ = [("cbData", wintypes.DWORD), ("pbData", ctypes.POINTER(ctypes.c_char))]

    _crypt32 = ctypes.windll.crypt32
    _kernel32 = ctypes.windll.kernel32
    _UI_FORBIDDEN = 0x1

    def _call(data: bytes, protect: bool) -> bytes:
        buf = ctypes.create_string_buffer(data, len(data))
        inp = _Blob(len(data), ctypes.cast(buf, ctypes.POINTER(ctypes.c_char)))
        out = _Blob()
        fn = _crypt32.CryptProtectData if protect else _crypt32.CryptUnprotectData
        if not fn(ctypes.byref(inp), None, None, None, None, _UI_FORBIDDEN, ctypes.byref(out)):
            raise OSError("DPAPI : échec")
        try:
            return ctypes.string_at(out.pbData, out.cbData)
        finally:
            _kernel32.LocalFree(out.pbData)

    def protect(text: str) -> str:
        return _PREFIX + base64.b64encode(_call(text.encode("utf-8"), True)).decode("ascii")

    def unprotect(stored: str) -> str:
        if not stored.startswith(_PREFIX):
            return stored  # ancien fichier en clair
        return _call(base64.b64decode(stored[len(_PREFIX):]), False).decode("utf-8")
else:
    def protect(text: str) -> str:
        return text

    def unprotect(stored: str) -> str:
        if stored.startswith(_PREFIX):
            raise OSError("secret chiffré sur un autre système")
        return stored


def read_secret(path: Path) -> str:
    stored = path.read_text(encoding="utf-8")
    try:
        return unprotect(stored)
    except (OSError, ValueError):
        # Indéchiffrable ici (autre compte Windows, autre PC) : copie gardée à côté AVANT que l'appelant, qui repart
        # à vide, ne réécrive le fichier. Rien n'est perdu ; la copie se relit depuis le bon compte.
        # Nom tiré du contenu : chaque fichier illisible différent est gardé, le même n'est copié qu'une fois.
        empreinte = hashlib.sha256(stored.encode("utf-8")).hexdigest()[:12]
        copie = path.with_name(f"{path.name}.illisible-{empreinte}.bak")
        if not copie.exists():
            shutil.copy2(path, copie)
        raise


def write_secret(path: Path, text: str) -> None:
    """Écriture atomique, droits 600 (sans effet sous Windows, où DPAPI protège le contenu)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(protect(text), encoding="utf-8")
    try:
        os.chmod(tmp, 0o600)
    except OSError:
        pass
    tmp.replace(path)
