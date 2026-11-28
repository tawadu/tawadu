# ar — city.ftl — Phase 6 Fluent catalog
# Source of record: docs/city-ui-strings.md §4 (Phase 6 prep, Quill).
# Arabic: docs verbatim; plural/select syntax injected for 6 keys.
# Latin travels as { $… } placeholders, each rendered in its own run.

phase5-city-picker-title = اختيار المدينة
phase5-city-picker-back = العودة إلى الإعدادات
phase5-city-search-placeholder = ابحث عن مدينة — بالإنجليزية أو العربية
phase5-city-results-count = {
    [one] { $n } مدينة
   *[two] { $n } مدينتان
   *[few] { $n } مدن
   *[many] { $n } ذكرةً
   *[other] { $n } ذكة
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
phase5-city-manual-error-both = يجب أن يكون خط العرض بين { $min } و { $max }. ويجب أن يكون خط الطول بين { $min } و { $max }.
