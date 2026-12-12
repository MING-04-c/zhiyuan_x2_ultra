selector_to_html = {"a[href=\"sudo.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.2 </span>\u6743\u9650\u7ba1\u7406 \uff08\u5f85\u4e0a\u7ebf\uff09<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"diag_codes.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.3 </span>\u8bca\u65ad\u7801\u53c2\u8003\u8868<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u672c\u9875\u5217\u51fa\u5bf9\u4e8c\u5f00\u7528\u6237\u5f00\u653e\u7684\u8bca\u65ad\u7801\uff0c\u4f9b\u8ba2\u9605 <code class=\"docutils literal notranslate\"><span class=\"pre\">/aima/hds/diag_code_list</span></code> \u8bdd\u9898\u65f6\u89e3\u6790 <code class=\"docutils literal notranslate\"><span class=\"pre\">diag_code</span></code> \u5b57\u6bb5\u4f7f\u7528\u3002</strong></p><p>\u8bca\u65ad\u7801\u901a\u8fc7 HDS \u7684\u8bdd\u9898\u63a5\u53e3\u5b9e\u65f6\u63a8\u9001\uff0c\u5b57\u6bb5\u8bf4\u660e\u89c1 <a class=\"reference internal\" href=\"fault.html\"><span class=\"std std-doc\">\u6545\u969c\u5904\u7406</span></a>\u3002\u540e\u5904\u7406 <code class=\"docutils literal notranslate\"><span class=\"pre\">robot_sig</span></code> \u7684\u5b8c\u6574\u53d6\u503c\u89c1 <a class=\"reference internal\" href=\"fault.html#post-processing-signal\"><span class=\"std std-ref\">\u6545\u969c\u5904\u7406 - \u540e\u5904\u7406\u4fe1\u53f7</span></a>\u3002</p>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3 </span>\u6545\u969c\u4e0e\u7cfb\u7edf\u7ba1\u7406\u6a21\u5757<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u667a\u5143\u673a\u5668\u4ebaX2 SDK\u6545\u969c\u4e0e\u7cfb\u7edf\u7ba1\u7406\u6a21\u5757 - \u63d0\u4f9b\u6545\u969c\u8bca\u65ad\u548c\u7cfb\u7edf\u7ba1\u7406\u529f\u80fd</strong></p><p>\u6545\u969c\u4e0e\u7cfb\u7edf\u7ba1\u7406\u6a21\u5757\u662f\u667a\u5143\u673a\u5668\u4ebaX2 SDK\u7684\u91cd\u8981\u7ec4\u4ef6\uff0c\u63d0\u4f9b\u4e86\u673a\u5668\u4eba\u6545\u969c\u8bca\u65ad\u548c\u7cfb\u7edf\u7ba1\u7406\u7684\u80fd\u529b\u3002\u901a\u8fc7\u8fd9\u4e9b\u63a5\u53e3\uff0c\u5f00\u53d1\u8005\u53ef\u4ee5\u53ca\u65f6\u53d1\u73b0\u548c\u5904\u7406\u673a\u5668\u4eba\u6545\u969c\uff0c\u7ba1\u7406\u7cfb\u7edf\u6743\u9650\uff0c\u76d1\u63a7\u7cfb\u7edf\u72b6\u6001\uff0c\u786e\u4fdd\u673a\u5668\u4eba\u7684\u5b89\u5168\u7a33\u5b9a\u8fd0\u884c\u3002</p>", "a[href=\"fault.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.1 </span>\u6545\u969c\u5904\u7406<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>\u6545\u969c\u5904\u7406\u5b50\u6a21\u5757\u7531\u5065\u5eb7\u8bca\u65ad\u7cfb\u7edf\uff08HDS, Health Diagnostic System\uff09\u5b9e\u73b0\uff0c\u63d0\u4f9b\u673a\u5668\u4eba\u8fd0\u884c\u65f6\u7684\u8bca\u65ad\u7801\u3001\u544a\u8b66\u7801\u3001\u540e\u5904\u7406\u4fe1\u53f7\u7684\u5b9e\u65f6\u8ba2\u9605\u80fd\u529b\uff0c\u4ee5\u53ca\u5386\u53f2\u4e8b\u4ef6\u7684\u67e5\u8be2\u63a5\u53e3\u3002</strong></p>"}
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
