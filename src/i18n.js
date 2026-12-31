const I18N={},IX={ja:0,ko:1,fr:2,de:3,es:4};
`Library|ライブラリ|보관함|Photothèque|Mediathek|Fototeca
Pinned|ピンで固定|고정됨|Épinglés|Angeheftet|Fijados
Favorites|お気に入り|즐겨찾기|Favoris|Favoriten|Favoritos
Recently Saved|最近保存した項目|최근 저장|Enregistrés récemment|Zuletzt gesichert|Guardado recientemente
Recently Deleted|最近削除した項目|최근 삭제|Supprimés récemment|Zuletzt gelöscht|Eliminado recientemente
Albums|アルバム|앨범|Albums|Alben|Álbumes
Folders|フォルダ|폴더|Dossiers|Ordner|Carpetas
Media Types|メディアタイプ|미디어 유형|Types de médias|Medienarten|Tipos de contenido
Videos|ビデオ|비디오|Vidéos|Videos|Vídeos
Screenshots|スクリーンショット|스크린샷|Captures d’écran|Bildschirmfotos|Capturas
Settings|設定|설정|Réglages|Einstellungen|Ajustes
Select|選択|선택|Sélectionner|Auswählen|Seleccionar
Select All|すべて選択|모두 선택|Tout sélectionner|Alle auswählen|Seleccionar todo
Cancel|キャンセル|취소|Annuler|Abbrechen|Cancelar
Done|完了|완료|Terminé|Fertig|OK
Edit|編集|편집|Modifier|Bearbeiten|Editar
Adjust|調整|조절|Ajuster|Anpassen|Ajustar
Filters|フィルタ|필터|Filtres|Filter|Filtros
Crop|切り取り|자르기|Recadrer|Zuschneiden|Recortar
Search|検索|검색|Rechercher|Suchen|Buscar
Oldest First|古い順|오래된 순|Plus anciens|Älteste zuerst|Más antiguas
Newest First|新しい順|최신 순|Plus récents|Neueste zuerst|Más recientes
Copy|コピー|복사|Copier|Kopieren|Copiar
Copied|コピーしました|복사됨|Copié|Kopiert|Copiado
Delete|削除|삭제|Supprimer|Löschen|Eliminar
Recover|復元|복구|Récupérer|Wiederherstellen|Recuperar
Info|情報|정보|Infos|Info|Información
Language|言語|언어|Langue|Sprache|Idioma
Reset|リセット|재설정|Réinitialiser|Zurücksetzen|Restablecer
Close|閉じる|닫기|Fermer|Schließen|Cerrar
Appearance|外観|화면 모드|Apparence|Erscheinungsbild|Apariencia
Auto|自動|자동|Auto|Automatisch|Automático
Light|ライト|라이트|Clair|Hell|Claro
Dark|ダーク|다크|Sombre|Dunkel|Oscuro
Off|オフ|끔|Désactivé|Aus|No
New Album|新規アルバム|새 앨범|Nouvel album|Neues Album|Nuevo álbum
Rename|名前を変更|이름 변경|Renommer|Umbenennen|Renombrar
Add to Album|アルバムに追加|앨범에 추가|Ajouter à l’album|Zum Album hinzufügen|Añadir al álbum
Exposure|露出|노출|Exposition|Belichtung|Exposición
Brightness|明るさ|밝기|Luminosité|Helligkeit|Brillo
Contrast|コントラスト|대비|Contraste|Kontrast|Contraste
Saturation|彩度|채도|Saturation|Sättigung|Saturación
Rotate|回転|회전|Pivoter|Drehen|Girar
Flip|反転|뒤집기|Retourner|Spiegeln|Voltear
Original|オリジナル|원본|Original|Original|Original
Screenshot|スクリーンショット|스크린샷|Capture d’écran|Bildschirmfoto|Captura
Screenshot Settings|スクリーンショット設定|스크린샷 설정|Réglages de capture|Bildschirmfoto-Einstellungen|Ajustes de captura
Save to Photos|“写真”に保存|사진에 저장|Enregistrer dans Photos|In Fotos sichern|Guardar en Fotos
Save to Files|“ファイル”に保存|파일에 저장|Enregistrer dans Fichiers|In Dateien sichern|Guardar en Archivos
Save to album|アルバムに保存|앨범에 저장|Enregistrer dans un album|In Album sichern|Guardar en álbum
Copy and Delete|コピーして削除|복사 후 삭제|Copier et supprimer|Kopieren und löschen|Copiar y eliminar
Delete Screenshot|スクリーンショットを削除|스크린샷 삭제|Supprimer la capture|Bildschirmfoto löschen|Eliminar captura
Open Photos Lite|Photos Lite を開く|Photos Lite 열기|Ouvrir Photos Lite|Photos Lite öffnen|Abrir Photos Lite
OCR Screenshot|OCR スクリーンショット|OCR 스크린샷|Capture OCR|OCR-Bildschirmfoto|Captura OCR
Quit|終了|종료|Quitter|Beenden|Salir
Keep in system tray|システムトレイに常駐|시스템 트레이에 유지|Garder dans la zone de notification|Im Infobereich behalten|Mantener en la bandeja
Start with Windows|Windows 起動時に開始|Windows 시작 시 실행|Lancer avec Windows|Mit Windows starten|Iniciar con Windows
Copy screenshots automatically|スクリーンショットを自動コピー|스크린샷 자동 복사|Copier les captures automatiquement|Bildschirmfotos automatisch kopieren|Copiar capturas automáticamente
Hide sub-albums|サブアルバムを隠す|하위 앨범 숨기기|Masquer les sous-albums|Unteralben ausblenden|Ocultar subálbumes
Tray menu style|トレイメニューの外観|트레이 메뉴 스타일|Style du menu|Menüstil|Estilo del menú
Native|標準|기본|Natif|Nativ|Nativo
Liquid Glass|リキッドグラス|리퀴드 글래스|Liquid Glass|Liquid Glass|Liquid Glass`.split('\n').forEach(l=>{const [k,...v]=l.split('|');I18N[k]=v});
const tr=(l,x)=>I18N[x]?.[IX[l]]||x,LOC=()=>({ja:'ja-JP',ko:'ko-KR',fr:'fr-FR',de:'de-DE',es:'es-ES',pt:'pt-BR',ru:'ru-RU',it:'it-IT'}[localStorage.lang]||'en-US');
`30 days|30日|30일|30 jours|30 Tage|30 días
7 days|7日|7일|7 jours|7 Tage|7 días
Add Folder|フォルダを追加|폴더 추가|Ajouter un dossier|Ordner hinzufügen|Añadir carpeta
All-in-one (region / window / desktop)|統合（範囲/ウインドウ/画面）|통합(영역/창/화면)|Tout-en-un|Kombiniert|Todo en uno
Auto (by language)|自動（言語別）|자동(언어별)|Auto (selon la langue)|Automatisch (nach Sprache)|Automático (según idioma)
Browse|参照|찾아보기|Parcourir|Durchsuchen|Examinar
Check|確認|확인|Vérifier|Prüfen|Comprobar
Choose Photos Folder|写真フォルダを選択|사진 폴더 선택|Choisir le dossier photo|Fotoordner wählen|Elegir carpeta de fotos
Classic|クラシック|클래식|Classique|Klassisch|Clásico
Click a box and press keys; Backspace clears. ESC leaves screenshot mode.|欄をクリックしてキーを入力。Backspaceで消去、ESCで撮影終了。|칸을 누르고 키 입력. Backspace 삭제, ESC 종료.|Cliquez puis tapez ; Retour efface, Échap quitte.|Feld anklicken, Tasten drücken; Rücktaste löscht, Esc beendet.|Haz clic y pulsa teclas; Retroceso borra, Esc sale.
Combined by parent folder|親フォルダごとにまとめる|상위 폴더별 합치기|Regrouper par dossier parent|Nach Oberordner zusammenfassen|Agrupar por carpeta superior
Dark mode|ダークモード|다크 모드|Mode sombre|Dunkelmodus|Modo oscuro
Light mode|ライトモード|라이트 모드|Mode clair|Hellmodus|Modo claro
Each folder separately|フォルダごと|폴더별|Chaque dossier séparément|Jeden Ordner einzeln|Cada carpeta por separado
Enable screenshot shortcuts|撮影ショートカットを有効化|캡처 단축키 사용|Activer les raccourcis de capture|Kurzbefehle aktivieren|Activar atajos de captura
Folder albums|フォルダアルバム|폴더 앨범|Albums de dossiers|Ordneralben|Álbumes de carpetas
Full screen|全画面|전체 화면|Plein écran|Vollbild|Pantalla completa
GIFs|GIF|GIF|GIF|GIFs|GIF
Icon characters|アイコン文字|아이콘 문자|Caractères d’icônes|Symbolzeichen|Caracteres de iconos
Icon font|アイコンフォント|아이콘 글꼴|Police d’icônes|Symbolschrift|Fuente de iconos
Lock Albums|アルバムをロック|앨범 잠금|Verrouiller les albums|Alben sperren|Bloquear álbumes
Lock Library|ライブラリをロック|보관함 잠금|Verrouiller la photothèque|Mediathek sperren|Bloquear fototeca
Lock Recently Deleted|削除項目をロック|최근 삭제 잠금|Verrouiller les supprimés|Gelöschte sperren|Bloquear eliminados
Lock the app|アプリをロック|앱 잠금|Verrouiller l’app|App sperren|Bloquear la app
Locks|ロック|잠금|Verrouillage|Sperren|Bloqueos
Never|しない|안 함|Jamais|Nie|Nunca
Paste a glyph from your icon font into a field to override it. Empty = automatic or built-in.|アイコンフォントの文字を貼ると置き換えます。空欄は自動/内蔵。|아이콘 글꼴 문자를 붙여 교체. 비우면 자동/기본.|Collez un glyphe pour remplacer. Vide = automatique.|Zeichen einfügen zum Ersetzen. Leer = automatisch.|Pega un glifo para sustituir. Vacío = automático.
Photo folders|写真フォルダ|사진 폴더|Dossiers photo|Fotoordner|Carpetas de fotos
Photos|写真|사진|Photos|Fotos|Fotos
Recently Deleted keeps|削除項目の保存期間|삭제 항목 보관 기간|Conservation des supprimés|Gelöschte behalten|Conservar eliminados
Region only|範囲のみ|영역만|Zone seulement|Nur Bereich|Solo región
Window only|ウインドウのみ|창만|Fenêtre seulement|Nur Fenster|Solo ventana
Remove Password|パスワードを削除|암호 제거|Supprimer le mot de passe|Passwort entfernen|Quitar contraseña
Set Password|パスワードを設定|암호 설정|Définir un mot de passe|Passwort festlegen|Definir contraseña
Restore removed folder albums|削除したアルバムを戻す|제거한 앨범 복원|Restaurer les albums retirés|Entfernte Alben wiederherstellen|Restaurar álbumes quitados
Rounded|角丸|둥글게|Arrondi|Abgerundet|Redondeado
Square|四角|사각|Carré|Eckig|Cuadrado
Save automatically when the preview slides away|プレビューが消えたら自動保存|미리보기가 사라지면 자동 저장|Enregistrer à la fermeture de l’aperçu|Beim Ausblenden automatisch sichern|Guardar al cerrar la vista previa
Screenshot folder|撮影の保存先|캡처 폴더|Dossier des captures|Bildschirmfoto-Ordner|Carpeta de capturas
Screenshot settings|撮影の設定|캡처 설정|Réglages de capture|Aufnahme-Einstellungen|Ajustes de captura
Show all hidden items|非表示項目をすべて表示|숨긴 항목 모두 표시|Afficher les éléments masqués|Alle ausgeblendeten zeigen|Mostrar ocultos
Sidebar shape|サイドバーの形|사이드바 모양|Forme de la barre latérale|Form der Seitenleiste|Forma de la barra lateral
Take a screenshot now|今すぐ撮影|지금 캡처|Capturer maintenant|Jetzt aufnehmen|Capturar ahora
Text font|文字フォント|텍스트 글꼴|Police du texte|Textschrift|Fuente del texto
Use icon font automatically|アイコンフォントを自動使用|아이콘 글꼴 자동 사용|Utiliser la police d’icônes|Symbolschrift automatisch nutzen|Usar fuente de iconos
Video|ビデオ|비디오|Vidéo|Video|Vídeo
Video editing (ffmpeg)|動画編集（ffmpeg）|동영상 편집(ffmpeg)|Montage vidéo (ffmpeg)|Videobearbeitung (ffmpeg)|Edición de vídeo (ffmpeg)
Window buttons|ウインドウボタン|창 버튼|Boutons de fenêtre|Fensterknöpfe|Botones de ventana
macOS style|macOSスタイル|macOS 스타일|Style macOS|macOS-Stil|Estilo macOS`.split('\n').forEach(l=>{const [k,...v]=l.split('|');I18N[k]=v});
I18N['Choose File']=['ファイルを選択','파일 선택','Choisir un fichier','Datei wählen','Elegir archivo'];
`Biblioteca|Медиатека|Libreria
Fixados|Закреплённые|Fissati
Favoritos|Избранное|Preferiti
Salvos recentemente|Недавно сохранённые|Salvati di recente
Apagados recentemente|Недавно удалённые|Eliminati di recente
Álbuns|Альбомы|Album
Pastas|Папки|Cartelle
Tipos de mídia|Типы медиа|Tipi di file
Vídeos|Видео|Video
Capturas de tela|Снимки экрана|Istantanee
Ajustes|Настройки|Impostazioni
Selecionar|Выбрать|Seleziona
Selecionar tudo|Выбрать все|Seleziona tutto
Cancelar|Отмена|Annulla
Concluído|Готово|Fine
Editar|Изменить|Modifica
Ajustar|Коррекция|Regola
Filtros|Фильтры|Filtri
Recortar|Обрезать|Ritaglia
Buscar|Поиск|Cerca
Mais antigas|Сначала старые|Meno recenti
Mais recentes|Сначала новые|Più recenti
Copiar|Копировать|Copia
Copiado|Скопировано|Copiato
Apagar|Удалить|Elimina
Recuperar|Восстановить|Recupera
Informações|Сведения|Informazioni
Idioma|Язык|Lingua
Redefinir|Сбросить|Ripristina
Fechar|Закрыть|Chiudi
Aparência|Оформление|Aspetto
Automático|Авто|Automatico
Claro|Светлая|Chiaro
Escuro|Тёмная|Scuro
Não|Выкл.|No
Novo álbum|Новый альбом|Nuovo album
Renomear|Переименовать|Rinomina
Adicionar ao álbum|Добавить в альбом|Aggiungi all’album
Exposição|Экспозиция|Esposizione
Brilho|Яркость|Luminosità
Contraste|Контраст|Contrasto
Saturação|Насыщенность|Saturazione
Girar|Повернуть|Ruota
Inverter|Отразить|Capovolgi
Original|Оригинал|Originale
Captura de tela|Снимок экрана|Istantanea
Ajustes de captura|Настройки снимков|Impostazioni istantanea
Salvar em Fotos|Сохранить в Фото|Salva in Foto
Salvar em Arquivos|Сохранить в Файлы|Salva in File
Salvar no álbum|Сохранить в альбом|Salva nell’album
Copiar e apagar|Скопировать и удалить|Copia ed elimina
Apagar captura|Удалить снимок|Elimina istantanea
Abrir Photos Lite|Открыть Photos Lite|Apri Photos Lite
Captura com OCR|Снимок с OCR|Istantanea OCR
Sair|Выход|Esci
Manter na bandeja|Сворачивать в трей|Mantieni nell’area di notifica
Iniciar com o Windows|Запускать с Windows|Avvia con Windows
Copiar capturas automaticamente|Автокопирование снимков|Copia automatica istantanee
Ocultar subálbuns|Скрыть подальбомы|Nascondi sottoalbum
Estilo do menu|Стиль меню|Stile del menu
Nativo|Системный|Nativo
Liquid Glass|Liquid Glass|Liquid Glass
30 dias|30 дней|30 giorni
7 dias|7 дней|7 giorni
Adicionar pasta|Добавить папку|Aggiungi cartella
Tudo em um|Всё в одном|Tutto in uno
Automático (idioma)|Авто (по языку)|Automatico (lingua)
Procurar|Обзор|Sfoglia
Verificar|Проверить|Controlla
Escolher pasta de fotos|Выбрать папку с фото|Scegli cartella foto
Clássico|Классический|Classico
Clique e pressione as teclas; Backspace limpa, Esc sai.|Щёлкните и нажмите клавиши; Backspace — очистить, Esc — выйти.|Clicca e premi i tasti; Backspace cancella, Esc esce.
Agrupar pela pasta superior|Объединять по родительской папке|Raggruppa per cartella superiore
Modo escuro|Тёмный режим|Modalità scura
Modo claro|Светлый режим|Modalità chiara
Cada pasta separada|Каждая папка отдельно|Ogni cartella separata
Ativar atalhos de captura|Включить горячие клавиши|Attiva scorciatoie
Álbuns de pastas|Альбомы папок|Album delle cartelle
Tela inteira|Весь экран|Schermo intero
GIFs|GIF|GIF
Caracteres de ícones|Символы значков|Caratteri icona
Fonte de ícones|Шрифт значков|Font icone
Bloquear álbuns|Заблокировать альбомы|Blocca album
Bloquear biblioteca|Заблокировать медиатеку|Blocca libreria
Bloquear apagados|Заблокировать удалённые|Blocca eliminati
Bloquear o app|Заблокировать приложение|Blocca l’app
Bloqueios|Блокировки|Blocchi
Nunca|Никогда|Mai
Cole um glifo para substituir. Vazio = automático.|Вставьте символ для замены. Пусто — авто.|Incolla un glifo per sostituire. Vuoto = automatico.
Pastas de fotos|Папки с фото|Cartelle foto
Fotos|Фото|Foto
Manter apagados por|Хранить удалённые|Conserva eliminati
Só região|Только область|Solo area
Só janela|Только окно|Solo finestra
Remover senha|Убрать пароль|Rimuovi password
Definir senha|Задать пароль|Imposta password
Restaurar álbuns removidos|Вернуть удалённые альбомы|Ripristina album rimossi
Arredondado|Скруглённая|Arrotondata
Quadrado|Квадратная|Quadrata
Salvar ao fechar a prévia|Автосохранение при скрытии|Salva alla chiusura dell’anteprima
Pasta de capturas|Папка снимков|Cartella istantanee
Ajustes de captura de tela|Параметры снимков|Opzioni istantanee
Mostrar itens ocultos|Показать скрытые|Mostra elementi nascosti
Forma da barra lateral|Форма боковой панели|Forma barra laterale
Capturar agora|Сделать снимок|Cattura ora
Fonte do texto|Шрифт текста|Font del testo
Usar fonte de ícones|Использовать шрифт значков|Usa font icone
Vídeo|Видео|Video
Edição de vídeo (ffmpeg)|Редактор видео (ffmpeg)|Modifica video (ffmpeg)
Botões da janela|Кнопки окна|Pulsanti finestra
Estilo macOS|Стиль macOS|Stile macOS`.split('\n').forEach((l,i,a)=>{const k=Object.keys(I18N).filter(x=>x!='Choose File');if(a.length==k.length)I18N[k[i]].push(...l.split('|'))});
Object.assign(IX,{pt:5,ru:6,it:7});I18N['Choose File'].push('Escolher arquivo','Выбрать файл','Scegli file');
