selector_to_html = {"a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.2.4 </span>LinkSoul Cloud Interaction<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><h2>About LinkSoul<a class=\"headerlink\" href=\"#linksoul\" title=\"Link to this heading\">\uf0c1</a></h2><p><a class=\"reference external\" href=\"https://linksoul.agibot.com\">LinkSoul</a> is AgiBot\u2019s cloud interaction platform, providing cloud-based AI interaction capabilities for robots. Developers configure and publish custom agents on the LinkSoul platform, then connect via LinkSoul-AgentSDK from the robot side or third-party cloud to enable secondary development of cloud interaction, including speech recognition, semantic understanding, text generation, and speech synthesis for end-to-end human-robot interaction.</p><p>For platform usage, refer to the <a class=\"reference external\" href=\"https://agirobot.feishu.cn/wiki/Htgvwrir2inOW1kSQbTc7kYsnOc\">LinkSoul User Manual</a>.</p>", "a[href=\"#linksoul\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">About LinkSoul<a class=\"headerlink\" href=\"#linksoul\" title=\"Link to this heading\">\uf0c1</a></h2><p><a class=\"reference external\" href=\"https://linksoul.agibot.com\">LinkSoul</a> is AgiBot\u2019s cloud interaction platform, providing cloud-based AI interaction capabilities for robots. Developers configure and publish custom agents on the LinkSoul platform, then connect via LinkSoul-AgentSDK from the robot side or third-party cloud to enable secondary development of cloud interaction, including speech recognition, semantic understanding, text generation, and speech synthesis for end-to-end human-robot interaction.</p><p>For platform usage, refer to the <a class=\"reference external\" href=\"https://agirobot.feishu.cn/wiki/Htgvwrir2inOW1kSQbTc7kYsnOc\">LinkSoul User Manual</a>.</p>", "a[href=\"#id2\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">Technical Architecture<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h2><p>The AgiBot cloud interaction platform provides a comprehensive closed-loop capability for secondary development:</p>", "a[href=\"#id3\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">Usage Steps<a class=\"headerlink\" href=\"#id3\" title=\"Link to this heading\">\uf0c1</a></h2><p>For the complete steps of platform-side configuration (enabling SDK template creation permission, creating the template, configuring the agent, and connectivity testing) and LinkSoul-AgentSDK integration, refer to <a class=\"reference external\" href=\"https://agirobot.feishu.cn/wiki/NOQUwwgDfiF71okWa2zcth4un0f\">SOP: LinkSoul Platform Agent SDK Secondary Development Configuration</a>.</p>"}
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
