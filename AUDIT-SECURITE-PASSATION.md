# Passation — audit de sécurité du 2026-12-08

Branche : `security/audit-2026-12-08`. Créée par une session Claude à la demande de Momo.
Rapport complet et vue d'ensemble : projet Claude « GITHUB HEIPHAISTOS », docs `claude/audit-securite-github-2026-12-08.md` et `claude/passation-corrections-securite.md`.

**Rien n'a été compilé ni testé.** Les commits ne touchent que des lockfiles, des fichiers de config et de la doc. Avant de fusionner : build + tests.

## Fait sur cette branche

- base: master @ 650e04e
- npm audit fix [client/package-lock.json] rc=0: found 0 vulnerabilities
- commit: fix(deps): npm audit fix (lockfile uniquement)
- cargo update [client/src-tauri/Cargo.lock] tentés=11 échecs=2 ['zvariant@5.12.0', 'zvariant_derive@5.12.0']
- commit: fix(deps): cargo update ciblé sur les crates vulnérables
- pip [server/requirements-web.txt] relevés=[] ignorés=['aiohttp==3.9.5 -> 3.14.4 (non épinglé avec == dans le fichier)', 'anyio==4.9.0 -> 4.14.2 (non épinglé avec == dans le fichier)', 'certifi==2026.7.22 -> 2026.10.18 (non épinglé avec == dans le fichier)', 'idna==3.9.0 -> 3.15 (non épinglé avec == dans le fichier)']
- pip [server/requirements.txt] relevés=[] ignorés=['aiohttp==3.9.5 -> 3.14.4 (non épinglé avec == dans le fichier)', 'certifi==2026.7.22 -> 2026.10.18 (non épinglé avec == dans le fichier)', 'diskcache==5.6.3 (pas de version corrigée)', 'httpcore2==2.9.1 -> 2.10.0 (non épinglé avec == dans le fichier)', 'httpx2==2.9.1 -> 2.12.0 (non épinglé avec == dans le fichier)', 'pygments==2.9.0 -> 2.20.0 (non épinglé avec == dans le fichier)', 'requests==2.9.2 -> 2.33.0 (non épinglé avec == dans le fichier)']
- commit: chore: active Dependabot (mises à jour hebdomadaires groupées)
- commit: docs: ajoute SECURITY.md

## Vulnérabilités de dépendances (OSV)

- Avant : 5 critiques, 56 hautes, 51 moyennes, 24 basses
- Après : 5 critiques, 56 hautes, 50 moyennes, 16 basses
- Critiques/hautes restantes : aiohttp@3.9.5, anyio@4.9.0, certifi@2026.7.22, httpcore2@2.9.1, httpx2@2.9.1, requests@2.9.2

## Reste à faire ici

- Les alertes Python (aiohttp, anyio, certifi, requests…) portent sur des dépendances **transitives non épinglées** : OSV a supposé la plus ancienne version autorisée. Ce ne sont pas forcément les versions installées. Vraie correction : générer un fichier verrouillé (`uv pip compile` ou `pip-compile`) pour `server/requirements*.txt` et le versionner.
- `cargo update` impossible pour `zvariant` / `zvariant_derive` 5.12.0 (contrainte amont).
- Compiler et lancer les tests, puis ouvrir la PR vers la branche par défaut.
- Supprimer ce fichier avant la fusion.

## Ajout du second passage (18 h 30)
- Fait : `server/core/web_search.py` analyse le XML distant avec `defusedxml` ; `defusedxml>=0.7.1` ajouté à `server/requirements.txt` et `requirements-web.txt`.
- Reste : tester la recherche web.
