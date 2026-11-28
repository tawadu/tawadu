# ar — highlat.ftl — Phase 6 Fluent catalog
# Source of record: docs/highlat-ui-strings.md §4 (Phase 6 prep, Quill).
# Arabic: docs verbatim; plural/select syntax injected for 6 keys.
# Latin travels as { $… } placeholders, each rendered in its own run.

phase5-highlat-heading = قاعدة خطوط العرض العليا
phase5-highlat-rule-middle = منتصف الليل
phase5-highlat-rule-seventh = سُبع الليل
phase5-highlat-rule-angle = زاوية الشفق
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
phase5-highlat-variance = {
    [one] قد تختلف المصادر بنحو دقيقة واحدة. يمكنك ضبط أي صلاة أدناه.
    [two] قد تختلف المصادر بنحو دقيقتين. يمكنك ضبط أي صلاة أدناه.
    [few] قد تختلف المصادر بنحو { $minutes } دقائق. يمكنك ضبط أي صلاة أدناه.
    [many] قد تختلف المصادر بنحو { $minutes } دقيقةً. يمكنك ضبط أي صلاة أدناه.
   *[other] قد تختلف المصادر بنحو { $minutes } دقيقة. يمكنك ضبط أي صلاة أدناه.
}
phase5-highlat-finetune = ضبط دقيق للأوقات
phase5-highlat-strip-title-estimated = بعض الأوقات مُقدَّرة
phase5-highlat-strip-rule-estimated = {
    [one] يُقدَّر { $events } باستخدام { $rule }
   *[two] يُقدَّرَان { $events } باستخدام { $rule }
   *[few] يُقدَّرون { $events } باستخدام { $rule }
   *[many] يُقدَّرون { $events } باستخدام { $rule }
   *[other] يُقدَّرون { $events } باستخدام { $rule }
}
phase5-highlat-strip-plain-estimated = {
    [one] يُقدَّر { $events }
   *[two] يُقدَّرَان { $events }
   *[few] يُقدَّرون { $events }
   *[many] يُقدَّرون { $events }
   *[other] يُقدَّرون { $events }
}
phase5-highlat-strip-undefined = {
    [one] { $events }: لا وقت محدد
   *[two] { $events }: لا وقت محدد
   *[few] { $events }: لا وقت محدد
   *[many] { $events }: لا وقت محدد
   *[other] { $events }: لا وقت محدد
}
phase5-highlat-moonsighting-substitution = عند هذا خط العرض، تُقدَّر { $events } تقديراً موسمياً بطريقة لجنة رؤية الهلال.
phase5-highlat-sun-never-reaches = الشمس لا تصل إلى زاوية الشفق هنا اليوم، لذا { $estimated }
phase5-highlat-sun-computed = الشروق والغروب محسوبان من الشمس.
phase5-highlat-variance-unknown = قد تختلف المصادر في الأوقات. يمكنك ضبط أي صلاة أدناه.
