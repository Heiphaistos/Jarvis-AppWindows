import sys

from utils.secret_store import read_secret, write_secret


def test_aller_retour_chiffre_et_ancien_clair(tmp_path):
    p = tmp_path / "providers.json"
    write_secret(p, '{"cle": "sk-secret"}')
    assert read_secret(p) == '{"cle": "sk-secret"}'
    if sys.platform == "win32":
        assert "sk-secret" not in p.read_text(encoding="utf-8")
    old = tmp_path / "ancien.json"
    old.write_text('{"a": 1}', encoding="utf-8")
    assert read_secret(old) == '{"a": 1}'


def test_illisible_copie_gardee_avant_ecrasement(tmp_path):
    import pytest
    p = tmp_path / "providers.json"
    p.write_text("JARVIS-DPAPI1:" + "AAAA" * 8, encoding="utf-8")  # blob d'un autre compte : indéchiffrable
    if sys.platform != "win32":
        return
    with pytest.raises(OSError):
        read_secret(p)
    with pytest.raises(OSError):
        read_secret(p)  # second échec : toujours une seule copie
    copies = list(tmp_path.glob("providers.json.illisible*.bak"))
    assert len(copies) == 1 and copies[0].read_text(encoding="utf-8") == p.read_text(encoding="utf-8")
