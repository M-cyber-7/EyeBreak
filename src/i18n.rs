use chrono::Datelike;
use eframe::egui::{Context, Id};
use std::sync::LazyLock;
use unicode_bidi::{BidiInfo, Level};

pub fn set(ctx: &Context, arabic: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new("arabic"), arabic));
}
pub fn rtl(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new("arabic")).unwrap_or_default())
}

// Native menus and Win32 DrawText accept logical Unicode order.
pub fn raw(ar: bool, s: &str) -> &str {
    if !ar {
        return s;
    }
    match s {
        "Eye Break" => "راحة العين",
        "Open Eye Break" => "فتح راحة العين",
        "Start / pause" => "بدء أو إيقاف مؤقت",
        "Quit" => "خروج",
        "Today" => "اليوم",
        "Settings" => "الإعدادات",
        "Timers" => "المؤقتات",
        "Reminders" => "التذكيرات",
        "Sounds" => "الأصوات",
        "General" => "عام",
        "Themes" => "المظهر",
        "Language" => "اللغة",
        "FOCUS TIMER" => "مؤقت التركيز",
        "BREAK DUE" => "حان وقت الراحة",
        "PAUSED" => "متوقف مؤقتًا",
        "EYE BREAK" => "راحة العين",
        "Start when you're ready" => "ابدأ عندما تكون مستعدًا",
        "Relax your eyes and look into the distance" => "أرح عينيك وانظر إلى مكان بعيد",
        "Start break" => "ابدأ الراحة",
        "Ⅱ   Pause" => "إيقاف مؤقت  Ⅱ",
        "▶   Resume" => "متابعة  ◀",
        "▶   Start focus" => "ابدأ التركيز  ◀",
        "Break now" => "استراحة الآن",
        "Skip break" => "تخطي الراحة",
        "Reset" => "إعادة",
        "Hydration" => "شرب الماء",
        "Eye breaks" => "استراحات العين",
        "Off" => "متوقف",
        "Drink now" => "اشرب الآن",
        "Snooze" => "تأجيل",
        "Undo" => "تراجع",
        "Last 7 days" => "آخر 7 أيام",
        "Click to type or drag to adjust" => "انقر للكتابة أو اسحب لتعديل القيمة",
        "Focus duration" => "مدة التركيز",
        "Break duration" => "مدة الراحة",
        "Minimum 5 seconds. Changes apply next session or after reset." => {
            "الحد الأدنى 5 ثوانٍ. تسري التغييرات في الجلسة التالية أو بعد إعادة الضبط."
        }
        "Wait for me to start each break" => "انتظر حتى أبدأ كل استراحة",
        "Remind me to drink water" => "ذكّرني بشرب الماء",
        "Remind every" => "تكرار التذكير كل",
        "Snooze for" => "مدة التأجيل",
        "Glass size" => "حجم الكوب",
        "Daily goal" => "الهدف اليومي",
        "Preview popup" => "معاينة التذكير",
        "Show popup" => "إظهار التذكير",
        "Ask before starting the break" => "اسألني قبل بدء الاستراحة",
        "The countdown waits until you choose Start break." => {
            "يبدأ العد التنازلي عند اختيار «ابدأ الراحة»."
        }
        "Show on" => "شاشة العرض",
        "Offline · using primary" => "غير متصلة · تستخدم الرئيسية",
        "Follow primary screen" => "استخدام الشاشة الرئيسية",
        "All monitors" => "جميع الشاشات",
        "Primary" => "الرئيسية",
        "Secondary" => "الثانية",
        "Mouse" => "المؤشر",
        "Keep pointer in place" => "إبقاء المؤشر في مكانه",
        "Move pointer to popup" => "نقل المؤشر إلى التذكير",
        "Click through" => "تمرير النقرات",
        "Use Today or the tray to log water. Set auto-snooze below." => {
            "سجّل الماء من صفحة اليوم أو من أيقونة التطبيق."
        }
        "Clicks go to your apps. The Start prompt stays clickable." => {
            "تصل النقرات إلى تطبيقاتك ويبقى زر البدء متاحًا."
        }
        "Focuses the popup and moves the pointer to the main button." => {
            "ينتقل المؤشر مرة واحدة إلى الزر الرئيسي عند ظهور التذكير."
        }
        "Start as" => "طريقة العرض",
        "Full screen" => "ملء الشاشة",
        "Small popup" => "نافذة صغيرة",
        "Shrink to a small popup automatically" => "تصغير التذكير تلقائيًا إلى نافذة صغيرة",
        "Shrink after" => "التصغير بعد",
        "Auto-snooze popup" => "التأجيل التلقائي بعد",
        "0 keeps it open" => "0 يبقيها مفتوحة",
        "Choose a theme" => "اختر المظهر",
        "Applies to the dashboard, settings and reminders." => {
            "يسري المظهر على صفحة اليوم والإعدادات والتذكيرات."
        }
        "Forest" => "الغابة",
        "Ocean" => "المحيط",
        "Sunset" => "الغروب",
        "Midnight" => "منتصف الليل",
        "Sound cues" => "أصوات التنبيه",
        "Play reminder sounds" => "تشغيل أصوات التذكير",
        "Volume" => "مستوى الصوت",
        "Break starts" => "بدء الاستراحة",
        "Break ends" => "نهاية الاستراحة",
        "Drink water" => "شرب الماء",
        "Play" => "تشغيل",
        "Desktop" => "سطح المكتب",
        "Start focus timer when I open Eye Break" => "بدء مؤقت التركيز عند فتح التطبيق",
        "Launch and start timer at sign-in" => "تشغيل التطبيق والمؤقت عند تسجيل الدخول",
        "Keep dashboard on top" => "إبقاء التطبيق في المقدمة",
        "Reduce motion" => "تقليل الحركة",
        "Keep running in the tray when closed" => "استمرار التشغيل في الخلفية عند الإغلاق",
        "Shortcuts" => "اختصارات لوحة المفاتيح",
        "Space starts or pauses the timer on Today." => {
            "استخدم مفتاح المسافة لبدء المؤقت أو إيقافه مؤقتًا في صفحة اليوم."
        }
        "Take a break" => "خذ استراحة",
        "Log a glass" => "تسجيل كوب",
        "Press shortcut..." => "اضغط الاختصار…",
        "Set shortcut" => "تعيين اختصار",
        "Clear" => "مسح",
        "Use a modifier with a letter or digit, or a function key. Esc cancels." => {
            "استخدم مفتاح تعديل مع حرف أو رقم، أو مفتاح وظيفة. اضغط Esc للإلغاء."
        }
        "Quit Eye Break" => "إغلاق التطبيق",
        "Reminder preview" => "معاينة التذكير",
        "Time for water" => "حان وقت شرب الماء",
        "Ready for a break?" => "هل أنت مستعد للاستراحة؟",
        "Look into the distance" => "انظر إلى مكان بعيد",
        "Eye break" => "راحة العين",
        "Click-through preview · closes automatically" => "معاينة تمرير النقرات · تغلق تلقائيًا",
        "Log a glass from Today or the tray" => "سجّل كوبًا من صفحة اليوم أو أيقونة التطبيق",
        "Click-through · controls on Today" => "تمرير النقرات مفعّل · التحكم من صفحة اليوم",
        "Close preview" => "إغلاق المعاينة",
        "Resume" => "متابعة",
        "Pause" => "إيقاف مؤقت",
        "Chime" => "رنين",
        "Soft" => "هادئ",
        "Bell" => "جرس",
        "Marimba" => "ماريمبا",
        "Ding-Dong" => "دينغ دونغ",
        "Beep" => "صفير",
        "Digital" => "رقمي",
        "Alarm" => "منبه",
        "Drop" => "قطرة",
        "Rise" => "تصاعد",
        " min" => "د",
        " sec" => "ث",
        " ml" => "مل",
        " glasses" => "أكواب",
        "Settings unreadable. Saving disabled to protect your file." => {
            "تعذرت قراءة الإعدادات. تم تعطيل الحفظ لحماية ملفك."
        }
        "Tray unavailable. Closing the window will exit." => {
            "أيقونة التطبيق غير متاحة. إغلاق النافذة ينهي التطبيق."
        }
        "Mon" => "الإثنين",
        "Tue" => "الثلاثاء",
        "Wed" => "الأربعاء",
        "Thu" => "الخميس",
        "Fri" => "الجمعة",
        "Sat" => "السبت",
        "Sun" => "الأحد",
        _ => s,
    }
}

// Egui 0.29 draws glyphs in input order, so shape and reorder each Arabic line.
pub fn visual(s: &str) -> String {
    static SHAPER: LazyLock<arabic_reshaper::ArabicReshaper<'static>> =
        LazyLock::new(arabic_reshaper::ArabicReshaper::new);
    if !s.chars().any(|ch| ('\u{0600}'..='\u{06ff}').contains(&ch)) {
        return s.to_owned();
    }
    let shaped = SHAPER.reshape(s);
    let info = BidiInfo::new(&shaped, Some(Level::rtl()));
    if let Some(para) = info.paragraphs.first() {
        info.reorder_line(para, para.range.clone()).into_owned()
    } else {
        shaped
    }
}
pub fn text(ar: bool, s: &str) -> String {
    if !ar {
        return visual(s);
    }
    let translated = raw(ar, s);
    let source = if let Some(key) = s.strip_prefix("Shortcut unavailable: ") {
        format!("الاختصار غير متاح: {key}")
    } else if let Some(err) = s.strip_prefix("Startup setting failed: ") {
        format!("تعذر تغيير إعداد التشغيل: {err}")
    } else if let Some(err) = s.strip_prefix("Could not save: ") {
        format!("تعذر الحفظ: {err}")
    } else {
        return visual(translated);
    };
    visual(&source)
}
pub fn date(ar: bool) -> String {
    let d = chrono::Local::now();
    if !ar {
        return d.format("%a, %b %e").to_string();
    }
    let month = [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "مايو",
        "يونيو",
        "يوليو",
        "أغسطس",
        "سبتمبر",
        "أكتوبر",
        "نوفمبر",
        "ديسمبر",
    ][d.month0() as usize];
    format!(
        "{}، {} {}",
        raw(true, &d.format("%a").to_string()),
        d.day(),
        month
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_text_preserves_countdown() {
        let s = visual("المتبقي 12:34");
        assert!(s.contains("12:34"));
        assert!(!s.contains("المتبقي"));
        assert_eq!(text(false, "Today"), "Today");
        assert_eq!(text(false, "العربية"), visual("العربية"));
        assert_eq!(raw(true, "Today"), "اليوم");
    }
}
