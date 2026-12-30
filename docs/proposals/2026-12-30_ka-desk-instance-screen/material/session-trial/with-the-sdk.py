# Trial: start a session with the Agent SDK, answer its question, message it, resume it.
# Run it from a folder that holds an empty folder named work, with claude-agent-sdk installed.
import asyncio,time
from claude_agent_sdk import *
t0=time.time();log=lambda *a:print(f'A {time.time()-t0:5.1f}s',*a,flush=True)
async def can(tool,inp,ctx):
    if tool!='AskUserQuestion':
        ok=tool=='Bash' and inp.get('command','').strip()=='sleep 8'
        log('permission asked:',tool,inp.get('command'),ok);return PermissionResultAllow(updated_input=inp) if ok else PermissionResultDeny(message='trial')
    q=inp['questions'][0];log('QUESTION',q['question'],[o['label'] for o in q['options']])
    await asyncio.sleep(2);pick=q['options'][1]['label'];log('button pressed:',pick)
    return PermissionResultAllow(updated_input={**inp,'answers':{q['question']:pick}})
def opt(**k):return ClaudeAgentOptions(cwd='work',tools=['AskUserQuestion','Bash'],setting_sources=[],strict_mcp_config=True,can_use_tool=can,model='claude-haiku-5-5',max_turns=12,max_budget_usd=.5,**k)
sid=None
async def drain(c,n=1):
    global sid
    async for m in c.receive_messages():
        if isinstance(m,AssistantMessage):
            for b in m.content:
                if isinstance(b,TextBlock):log('says:',b.text[:200])
                elif isinstance(b,ToolUseBlock):log('uses',b.name)
        if isinstance(m,ResultMessage):
            sid=m.session_id;log('turn ended',m.subtype,'cost',m.total_cost_usd);n-=1
            if n==0:return
async def main():
    async with ClaudeSDKClient(opt()) as c:
        await c.query('Use the AskUserQuestion tool to ask me one question: "Publish the image?" with options "Publish it" and "Hold it". Then say in one short line what I chose.');await drain(c)
        await c.query('Run exactly `sleep 8` with Bash in the foreground, then say "slept".')
        async def mid():await asyncio.sleep(6);log('sending a message mid-work');await c.query('Also: the code word is heron. Say the code word when you are done.')
        x=asyncio.create_task(mid())
        try:await asyncio.wait_for(drain(c,2),22)
        except asyncio.TimeoutError:log('no second turn: the message joined the first')
        await x
    log('session closed')
    async with ClaudeSDKClient(opt(resume=sid)) as c:
        await c.query('In one line: what did I choose about the image, and what is the code word?');await drain(c)
asyncio.run(asyncio.wait_for(main(),75))

# What it printed on 2026-12-30:
#   A   4.7s uses AskUserQuestion
#   A   4.8s QUESTION Publish the image? ['Publish it', 'Hold it']
#   A   6.8s button pressed: Hold it
#   A   7.4s says: You chose to hold the image, so I won't publish it.
#   A   7.5s turn ended success cost 0.0011723299999999999
#   A   8.3s uses Bash
#   A  13.5s sending a message mid-work
#   A  20.9s says: slept
#   heron
#   A  21.8s turn ended success cost 0.00138165
#   A  29.5s no second turn: the message joined the first
#   A  29.8s session closed
#   A  30.9s says: You chose to hold the image, and the code word is heron.
#   A  30.9s turn ended success cost 0.0014559999999999998
