# Modèles de coffres

[English](README.md)

Des coffres Obsidian vides, prêts à copier. Ils suivent la structure attendue par les skills `memory-*`.

| Modèle | Nom de la copie | Contenu |
|---|---|---|
| [`memory`](memory) | `Memory` (nom exact) | Ce qui vaut partout : préférences, règles, décisions et leçons globales |
| [`company`](company) | Le nom de la société, une copie par société | Tout ce qui concerne une société : stratégie, produit, technique, projets, sessions |

Créez `Memory` en premier, car les coffres de société pointent vers lui. Tous les coffres doivent être côte à côte dans le même dossier :

```
knowledge/
├── Memory/
└── <Société>/
```

Chaque modèle contient une liste d'étapes de mise en service dans `00-09 - System/01 - Inbox`. Suivez-la, puis supprimez-la.

## Bon à savoir

- **Langue.** Les noms de dossiers et les notes sont en anglais. Vous pouvez traduire les notes : les skills écrivent dans la langue déjà utilisée par le coffre. Gardez tels quels les noms de dossiers et de fichiers, les propriétés et les valeurs de `status`.
- **Plugins.** Aucun n'est inclus. Les deux coffres ont besoin de [Templater](https://github.com/SilentVoid13/Templater), et `memory` utilise aussi [Excalidraw](https://github.com/zsviczian/obsidian-excalidraw-plugin) pour son schéma.
- **Fichiers `.gitkeep`.** Ils servent seulement à garder les dossiers vides dans Git. Obsidian ne les affiche pas.
