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
