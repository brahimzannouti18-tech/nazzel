# نزّل — Nazzel

برنامج تحميل فيديو وصوت، بلا إعلانات، بلا حساب، بلا حدود فالحجم ولا فالمدة.
كيخدم على الحاسوب، وكيتحل من الهاتف على نفس الواي فاي.

**[تحميل آخر إصدار](../../releases/latest)**

---

## شنو كاين

| الملف | شنو هو |
|---|---|
| `app.py` | البرنامج: سيرفر محلي صغير + `yt-dlp` + `ffmpeg`. |
| `static/` | الواجهة: عربي / فرنسي / إنجليزي، وضع ليلي ونهاري. |
| `start-windows.bat` | تشغيل بنقرة واحدة على ويندوز. |
| `start-mac.command` | نفس الشي على ماك. |
| `start-linux.sh` | نفس الشي على لينكس. |
| `android/nazzel.apk` | تطبيق أندرويد: شير شيت + فتح الروابط. |
| `extension/` | إضافة كروم/إيدج: زر تحميل فوق كل صفحة فيها فيديو. |
| `requirements.txt` | `yt-dlp` و `imageio-ffmpeg`. |

## التشغيل على ويندوز

1. ثبت [بايثون](https://www.python.org/downloads/) — فالأول ديال التثبيت عمّر ✅ **Add Python to PATH**.
2. دوبل كليك على `start-windows.bat`.
3. أول مرة كيحمل `yt-dlp` و `ffmpeg` (دقيقة تقريباً)، من بعد كيتحل المتصفح بوحدو.

```
On this computer :  http://localhost:8765
Network access   :  OFF - this computer only
```

خلي النافذة محلولة. ملي تسدها، البرنامج كيتوقف.

### ماك / لينكس

```bash
chmod +x start-mac.command && ./start-mac.command     # macOS
chmod +x start-linux.sh && ./start-linux.sh           # Linux
```

## الهاتف على نفس الواي فاي

مطفي افتراضياً: البرنامج كيسمع غير لهاد الحاسوب.

1. فالحاسوب: الإعدادات ← **الاتصال من الهاتف** ← شعلو. كيطلع رمز سري من 6 أرقام.
2. فالهاتف: حل `http://<IP-ديال-الحاسوب>:8765`، كتب الرمز، ودخل.
3. زيدو للشاشة الرئيسية: كروم ← النقاط الثلاثة ← **Add to Home screen**.

الرمز كيتبدل وقت ما بغيتي (الإعدادات ← بدّل الرمز). بلا الرمز، حتى جهاز آخر فالشبكة ما كيقدرش يحمل ولا يشوف الملفات.

## تطبيق الأندرويد

`nazzel.apk` — من صفحة [Releases](../../releases/latest) (تحميل مباشر، بلا فك ضغط).

- **شير شيت**: من أي تطبيق، Share على الرابط ← «نزّل» ← كيتحل والرابط معمور فيه.
- أول مرة: كتب عنوان البرنامج (`http://192.168.1.10:8765`) والرمز السري. كيتسجل.
- التحميلات كتمشي لمجلد **Downloads** ديال الهاتف.

**بصراحة:** هاد التطبيق غلاف أصلي (WebView) كيتصل بالبرنامج اللي خدام فالحاسوب. ماشي محرك تحميل مستقل — إلا كان الحاسوب مطفي، ما كيقدرش يحمل. التحميل كيتدار ب `yt-dlp` + `ffmpeg` على الحاسوب.

## إضافة كروم / إيدج

1. `chrome://extensions` ← شعل **Developer mode**.
2. **Load unpacked** ← اختار مجلد `extension`.
3. خلي البرنامج خدام: شريط «نزّل» كيبان فوق كل صفحة فيها فيديو، فيه «فيديو» و«صوت».

## الجودات

- غير الجودات اللي كاينين بحق فالفيديو (360p، 720p، 1080p…).
- **تكبير الدقة**: خيار زايد كيطلع ليك دقة أعلى من اللي كاينة. كتبان حادة أكثر، ولكن **ما كتزيدش تفاصيل حقيقية**.
- **أصلي بدون تحويل**: كيحفظ الملف كيف ما هو من المنصة.

## الصوت

MP3 / M4A / Opus / WAV. كياخد أحسن مسار صوتي متوفر.

## السرعة والحجم

- ما كاينش حد للحجم ولا للمدة — غير المساحة فالقرص.
- الإعدادات ← **عدد الاتصالات المتوازية** (الافتراضي 8، من 1 ل 32). ما كاين حتى تهدئة مقصودة.

## الخصوصية

- السيرفر كيسمع غير على `127.0.0.1` حتى تشعل الاتصال من الهاتف.
- ملي تشعلو: رمز سري إجباري، والملفات ما كيتوصلوش ليها بلا الرمز.
- بلا حساب، بلا تيليميتري، بلا إعلانات. كل شي كيبقى فالحاسوب ديالك.
- **ملفات تعريف الارتباط**: إلا خترتي متصفح فالإعدادات، `yt-dlp` كيقرا الجلسة ديالو محلياً وقت التحميل. البرنامج ما كيكتبش الكوكيز ولا ملفات الجلسة فأي بلاصة.

## إلا قال يوتيوب «تحقق أنك ماشي روبوت»

الإعدادات ← **ملفات تعريف الارتباط** ← اختار المتصفح اللي مسجل فيه الدخول. نفس الشي لإنستغرام وفيسبوك.

## شنو كيخدم وشنو لا

| المنصة | الحالة |
|---|---|
| يوتيوب | كيخدم. إلا طلب تحقق: ملفات تعريف الارتباط. |
| تيك توك | الفيديوهات العمومية. بعض المرات كيحتاج ملفات تعريف الارتباط. |
| إنستغرام | غالباً كيحتاج تسجيل الدخول (ملفات تعريف الارتباط). |
| فيسبوك | الفيديوهات العمومية، وبعضها كيحتاج تسجيل الدخول. |
| بينتريست، X، ساوندكلاود | كيخدمو. |
| فيميو | بعض الفيديوهات كتطلب تسجيل الدخول. |
| روابط مباشرة (mp4/mp3) | كيخدمو. |

المنصات كتتبدل، و`yt-dlp` كيتحدث باستمرار.

## العلامة المائية

البرنامج كيحمل الملف الأصلي اللي كتقدمه المنصة. على تيك توك وإنستغرام النسخة بلا علامة كتكون متوفرة غالباً، ولكن ماشي دائماً: بعض الفيديوهات ما كتكونش متوفرة إلا بالعلامة، وبعضها كيحتاج تسجيل الدخول.

## ملاحظة

حمّل غير المحتوى اللي عندك الحق فيه. بعض المنصات كتمنع التحميل فشروط الاستعمال ديالها.

## مشاكل شائعة

- **«ffmpeg missing»**: `python -m pip install -U imageio-ffmpeg`.
- **الهاتف ما كيتوصلش**: نفس الشبكة؟ جدار الحماية ديال ويندوز ← Allow access ← Private networks. والاتصال من الهاتف خاصو يكون مشعل.
- **البورت مشغول**: `python app.py --port 9000`.

---

## Français

Nazzel télécharge vidéo et audio depuis YouTube, TikTok, Instagram, Facebook, Pinterest, X, SoundCloud et les liens directs.
Lancement : `start-windows.bat` (Windows), `start-mac.command` (macOS), `start-linux.sh` (Linux). Interface locale sur `http://localhost:8765`.
Accès réseau désactivé par défaut ; pour le téléphone, activez-le dans les réglages et saisissez le code à 6 chiffres.
`nazzel.apk` : coquille Android (WebView) avec partage de lien — elle a besoin du programme sur l'ordinateur.
Extension Chrome/Edge dans `extension/` (Load unpacked).
Qualités réelles uniquement ; l'agrandissement est proposé mais n'ajoute aucun détail. Téléchargements parallèles, aucune limite de taille, aucune publicité.
Pas d'exécutable Windows : il faut Python 3 (une fois) puis le `.bat`.
YouTube/Instagram demandent parfois les cookies du navigateur (Réglages → Cookies).

## English

Nazzel downloads video and audio from YouTube, TikTok, Instagram, Facebook, Pinterest, X, SoundCloud and direct links.
Run `start-windows.bat` (Windows), `start-mac.command` (macOS) or `start-linux.sh` (Linux). Local UI at `http://localhost:8765`.
Network access is off by default; turn it on in Settings and enter the 6-digit code on the phone.
`nazzel.apk` is an Android WebView shell with a share-sheet target — it needs the desktop program running.
Browser extension in `extension/` (Load unpacked in Chrome/Edge).
Real qualities only; upscaling adds no detail. Parallel fragments, no size or length limits, no ads.
No Windows .exe: install Python 3 once, then use the `.bat`.
YouTube/Instagram sometimes need browser cookies (Settings → Cookies).
