selector_to_html = {"a[href=\"../interactor/lights.html#led-state-topic\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">\u706f\u5e26\u72b6\u6001\u8bdd\u9898<a class=\"headerlink\" href=\"#led-state-topic\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id4\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">\u7cfb\u7edf\u76d1\u63a7<a class=\"headerlink\" href=\"#id4\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"#pmu\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.4.2 </span>\u7535\u6e90\u7ba1\u7406\u5355\u5143 (PMU)<a class=\"headerlink\" href=\"#pmu\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u7535\u6e90\u7ba1\u7406\u5355\u5143\u63a5\u53e3\u63d0\u4f9b\u4e86\u673a\u5668\u4eba\u7535\u6e90\u7cfb\u7edf\u7684\u76d1\u63a7\u548c\u7ba1\u7406\u80fd\u529b\uff0c\u5305\u62ec\u7535\u6c60\u72b6\u6001\u3001\u7535\u538b\u7535\u6d41\u76d1\u63a7\u7b49\u529f\u80fd\u3002</strong></p>", "a[href=\"#id5\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">\u7535\u6e90\u7ba1\u7406\u8bdd\u9898<a class=\"headerlink\" href=\"#id5\" title=\"Link to this heading\">\uf0c1</a></h2><p><code class=\"docutils literal notranslate\"><span class=\"pre\">pmu_bool_status</span></code>\u5e03\u5c14\u4f4d\u72b6\u6001\u8bf4\u660e:</p>", "a[href=\"#id6\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">\u5b89\u5168\u6ce8\u610f\u4e8b\u9879<a class=\"headerlink\" href=\"#id6\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id2\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">\u7535\u6c60\u76d1\u63a7<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"#id3\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">\u7535\u6e90\u7ba1\u7406<a class=\"headerlink\" href=\"#id3\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"../FASM/diag_codes.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.3 </span>\u8bca\u65ad\u7801\u53c2\u8003\u8868<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u672c\u9875\u5217\u51fa\u5bf9\u4e8c\u5f00\u7528\u6237\u5f00\u653e\u7684\u8bca\u65ad\u7801\uff0c\u4f9b\u8ba2\u9605 <code class=\"docutils literal notranslate\"><span class=\"pre\">/aima/hds/diag_code_list</span></code> \u8bdd\u9898\u65f6\u89e3\u6790 <code class=\"docutils literal notranslate\"><span class=\"pre\">diag_code</span></code> \u5b57\u6bb5\u4f7f\u7528\u3002</strong></p><p>\u8bca\u65ad\u7801\u901a\u8fc7 HDS \u7684\u8bdd\u9898\u63a5\u53e3\u5b9e\u65f6\u63a8\u9001\uff0c\u5b57\u6bb5\u8bf4\u660e\u89c1 <a class=\"reference internal\" href=\"../FASM/fault.html\"><span class=\"std std-doc\">\u6545\u969c\u5904\u7406</span></a>\u3002\u540e\u5904\u7406 <code class=\"docutils literal notranslate\"><span class=\"pre\">robot_sig</span></code> \u7684\u5b8c\u6574\u53d6\u503c\u89c1 <a class=\"reference internal\" href=\"../FASM/fault.html#post-processing-signal\"><span class=\"std std-ref\">\u6545\u969c\u5904\u7406 - \u540e\u5904\u7406\u4fe1\u53f7</span></a>\u3002</p>", "a[href=\"#id1\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">\u6838\u5fc3\u529f\u80fd<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><h3>\u7535\u6c60\u76d1\u63a7<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h3>"}
skip_classes = ["headerlink", "sd-stretched-link"]

window.onload = function () {
    for (const [select, tip_html] of Object.entries(selector_to_html)) {
        const links = document.querySelectorAll(` ${select}`);
        for (const link of links) {
            if (skip_classes.some(c => link.classList.contains(c))) {
                continue;
            }

            tippy(link, {
                content: tip_html,
                allowHTML: true,
                arrow: true,
                placement: 'auto-start', maxWidth: 500, interactive: false, theme: 'material', duration: [300, 200], delay: [200, 100],

            });
        };
    };
    console.log("tippy tips loaded!");
};
