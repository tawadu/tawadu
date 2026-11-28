# Arabic — Phase 5 Fluent catalog
# Source of record: docs/phase5-ui-strings.md §4 (Phase 5 prep, Quill).
# Values are final Arabic copy. Latin travels in { $… } placeholders only.

phase5-city-picker-title = اختيار المدينة
phase5-city-picker-back = العودة إلى الإعدادات
phase5-city-search-placeholder = ابحث عن مدينة — بالإنجليزية أو العربية
phase5-city-results-count = { $n ->
        [one] { $n } city
       *[other] { $n } cities
    }
phase5-city-results-cap = تُعرض أول { $n } نتيجة — تابع الكتابة لتضييق البحث.
phase5-city-no-results-title = لا توجد نتائج مطابقة لـ«{ $query }»
phase5-city-no-results-body = جرّب الاسم بالعربية، أو أدخل الإحداثيات يدوياً، أو استخدم موقعك.
phase5-city-disambiguation = أماكن تحمل هذا الاسم: { $n } — اختر حسب المنطقة والدولة.
phase5-city-region-line = { $admin1 } · { $timezone }
phase5-city-country-line = { $country }
phase5-city-recent-heading = الأخيرة
phase5-city-search-offline = يعمل البحث دون اتصال عبر قائمة المدن المدمجة.
phase5-city-use-location = استخدم موقعي
phase5-city-use-location-privacy = تُقرأ مرة واحدة وتبقى على هذا الجهاز. لا يُرسَل شيء إلى أي مكان.
phase5-city-use-location-denied = تم رفض إذن الموقع — أدخل الإحداثيات يدوياً.
phase5-city-use-location-unavailable = الموقع غير متاح على هذا الجهاز — أدخل الإحداثيات يدوياً.
phase5-city-use-location-timeout = يستغرق الأمر وقتاً أطول من المعتاد — أدخل الإحداثيات يدوياً.
phase5-city-use-location-confirm-title = أستخدم هذه الإحداثيات؟
phase5-city-use-location-confirm-body = خط العرض { $lat } وخط الطول { $lon }. سيصبح هذا موقعك.
phase5-city-use-location-confirm-action = استخدام
phase5-city-manual-title = أدخل الإحداثيات يدوياً
phase5-city-manual-lat = خط العرض
phase5-city-manual-lon = خط الطول
phase5-city-manual-timezone = المنطقة الزمنية
phase5-city-manual-name = سمِّ هذا المكان (اختياري)
phase5-city-manual-apply = استخدم هذه الإحداثيات
phase5-city-manual-error-lat = يجب أن يكون خط العرض بين { $min } و { $max }.
phase5-city-manual-error-lon = يجب أن يكون خط الطول بين { $min } و { $max }.
phase5-city-manual-error-timezone = اختر المنطقة الزمنية.
phase5-city-selected-message = تم تعيين الموقع: { $name }.
phase5-city-attribution-label = بيانات المدن:
phase5-city-attribution-credit = { $credit }
phase5-city-tz-search-placeholder = ابحث عن منطقة زمنية
phase5-mosque-heading = المساجد
phase5-mosque-add = إضافة مسجد
phase5-mosque-name = اسم المسجد
phase5-mosque-name-ar = الاسم بالعربية (اختياري)
phase5-mosque-name-required = أدخل اسماً للحفظ.
phase5-mosque-offsets-heading = فروق الإقامة (بالدقائق بعد الأذان)
phase5-mosque-offset-fajr = الفجر
phase5-mosque-offset-dhuhr = الظهر
phase5-mosque-offset-asr = العصر
phase5-mosque-offset-maghrib = المغرب
phase5-mosque-offset-isha = العشاء
phase5-mosque-minutes-unit = { $n ->
        [one] دقيقة
        [two] دقيقتان
        [few] { $n } دقائق
        [many] { $n } دقيقةً
       *[other] { $n } دقيقة
    }
phase5-mosque-no-offsets = لم تُضبط فروق الإقامة
phase5-mosque-active-badge = مُفعّل
phase5-mosque-empty-title = لا توجد ملفات مساجد بعد
phase5-mosque-empty-body = أضف مسجدك للحصول على أوقات الإقامة.
phase5-mosque-remove = إزالة
phase5-mosque-remove-title = إزالة هذا المسجد؟
phase5-mosque-remove-body = سيُزال «{ $name }». لن يستخدم التطبيق مسجداً مفعّلاً.
phase5-mosque-remove-active-note = هذا هو المسجد المفعّل.
phase5-mosque-done = إتمام
phase5-mosque-home-caption = { $name } · { $offsets }
phase5-mosque-home-empty = اضبط فروق إقامة مسجدك
phase5-mosque-removed-status = أُزيل المسجد — لا يوجد مسجد مفعّل.
phase5-highlat-heading = قاعدة خطوط العرض العليا
phase5-highlat-rule-middle-desc = يقدّر الفجر قبل الشروق بنصف الليل، والعشاء بعد الغروب بنصف الليل، عندما لا تصل الشمس إلى زاوية الشفق.
phase5-highlat-rule-seventh-desc = يقدّر الفجر قبل الشروق بسُبع الليل، والعشاء بعد الغروب بسُبع الليل، عندما لا تصل الشمس إلى زاوية الشفق.
phase5-highlat-rule-angle-desc = يضع الفجر والعشاء عند جزء من الليل تحدده زوايا الشفق للطريقة المختارة، عندما لا تصل الشمس إلى تلك الزوايا.
phase5-highlat-selector-caption = تغيّر هذه القواعد الفجر والعشاء فقط، وقرب الدوائر القطبية فقط. وهي لا تخلق شروقاً ولا غروباً.
phase5-highlat-none = —
phase5-highlat-none-caption = لا وقت محدد
phase5-highlat-estimated = مُقدَّر
phase5-highlat-explain-title-day = شمس منتصف الليل في { $city }
phase5-highlat-explain-title-night = الليل القطبي في { $city }
phase5-highlat-explain-body-day = يقع { $city } داخل الدائرة القطبية. في هذا الوقت من العام لا تغيب الشمس أبداً، فلا يوجد شروق أو غروب يُحسب. { $details }
phase5-highlat-explain-body-night = يقع { $city } داخل الدائرة القطبية. في هذا الوقت من العام لا تشرق الشمس أبداً، فلا يوجد شروق أو غروب يُحسب. { $details }
phase5-highlat-explain-window = شمس منتصف الليل من { $from } إلى { $to }.
phase5-highlat-explain-window-night = الليل القطبي من { $from } إلى { $to }.
phase5-highlat-change-rule = تغيير القاعدة
phase5-highlat-why-rules = لماذا هذه القواعد؟
phase5-highlat-next-none = لا وقت محدد اليوم — اعرف لماذا
phase5-highlat-how-computed = كيف تُحساب هذه الأوقات
phase5-highlat-variance = قد تختلف المصادر بنحو { $minutes } دقائق. يمكنك ضبط أي صلاة أدناه.
phase5-highlat-finetune = ضبط دقيق للأوقات
phase5-highlat-strip-title-estimated = بعض الأوقات مُقدَّرة
phase5-highlat-moonsighting-substitution = عند هذا خط العرض، تُقدَّر { $events } تقديراً موسمياً بطريقة لجنة رؤية الهلال.
phase5-highlat-sun-never-reaches = الشمس لا تصل إلى زاوية الشفق هنا اليوم، لذا { $estimated }
phase5-highlat-sun-computed = الشروق والغروب محسوبان من الشمس.
phase5-highlat-variance-unknown = قد تختلف المصادر في الأوقات. يمكنك ضبط أي صلاة أدناه.
phase5-cal-title = التقويم
phase5-cal-primary-hijri = الهجري
phase5-cal-primary-gregorian = الميلادي
phase5-cal-today = اليوم
phase5-cal-nav-prev = الشهر السابق
phase5-cal-nav-next = الشهر التالي
phase5-cal-nav-disabled = التواريخ غير متاحة بعد { $bound }
phase5-cal-nav-disabled-before = التواريخ غير متاحة قبل { $bound }
phase5-cal-hijri-month-01 = محرم
phase5-cal-hijri-month-02 = صفر
phase5-cal-hijri-month-03 = ربيع الأول
phase5-cal-hijri-month-04 = ربيع الآخر
phase5-cal-hijri-month-05 = جمادى الأولى
phase5-cal-hijri-month-06 = جمادى الآخرة
phase5-cal-hijri-month-07 = رجب
phase5-cal-hijri-month-08 = شعبان
phase5-cal-hijri-month-09 = رمضان
phase5-cal-hijri-month-10 = شوال
phase5-cal-hijri-month-11 = ذو القعدة
phase5-cal-hijri-month-12 = ذو الحجة
phase5-cal-day-strip = أوقات هذا اليوم
phase5-cal-error-title = التواريخ غير متاحة
phase5-cal-error-body = جدول التاريخ الهجري لا يغطي هذا النطاق. التقويم الميلادي ما زال يعمل.
phase5-ramadan-banner-title = رمضان
phase5-ramadan-mode = وضع رمضان
phase5-ramadan-mode-desc = يقترح سمة رمضان، ويحوّل تنبيه الفجر إلى تذكير بالسحور وتنبيه المغرب إلى تذكير بالإفطار، ويميّز أيام رمضان في التقويم. لا يتغيّر شيء آخر.
phase5-ramadan-turn-on = تفعيل وضع رمضان
phase5-ramadan-turn-off = إيقاف وضع رمضان
phase5-ramadan-ended = انتهى شهر رمضان — أتريد إيقاف الوضع؟
phase5-ramadan-restore-theme = أأستعيد السمة السابقة؟
phase5-ramadan-confirm-on-title = أتريد تفعيل وضع رمضان؟
phase5-ramadan-confirm-off-title = أتريد إيقاف وضع رمضان؟
phase5-ramadan-confirm-off-body = أأستعيد السمة السابقة؟ تتوقف أسماء تنبيهي السحور والإفطار وعلامات التقويم.
phase5-cancel = إلغاء
phase5-error-db-missing-title = قاعدة بيانات المدن غير موجودة
phase5-error-db-missing-body = تعذّرت قراءة قاعدة بيانات المدن المدمجة. أعد تثبيت التطبيق لاستعادتها.
phase5-error-generic-title = حدث خطأ غير متوقع
phase5-error-generic-body = أعد المحاولة؛ فإن تكرر الخطأ فأعد تثبيت التطبيق.
phase5-city-manual-error-both = يجب أن يكون خط العرض بين { $min } و { $max }. ويجب أن يكون خط الطول بين { $min } و { $max }.
phase5-notify-suhur = تذكير بالسحور · { $title }
phase5-notify-iftar = تذكير بالإفطار · { $title }
