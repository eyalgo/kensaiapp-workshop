# Run it from a folder that holds an empty folder named work.
# the CLI alone, no SDK: what a Rust program could do itself
import json,subprocess,time,threading
t0=time.time();log=lambda *a:print(f'B {time.time()-t0:5.1f}s',*a,flush=True)
p=subprocess.Popen(['claude','-p','--input-format','stream-json','--output-format','stream-json','--verbose','--permission-prompt-tool','stdio','--tools','AskUserQuestion','--setting-sources','','--strict-mcp-config','--model','claude-haiku-5-5','--max-turns','6'],cwd='work',stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
threading.Timer(60,p.kill).start()
send=lambda o:(p.stdin.write(json.dumps(o)+'\n'),p.stdin.flush())
say=lambda s:send({'type':'user','message':{'role':'user','content':s}})
send({'type':'control_request','request_id':'1','request':{'subtype':'initialize'}})
say('Use the AskUserQuestion tool to ask me one question: "Publish the image?" with options "Publish it" and "Hold it". Then say in one short line what I chose.')
n=0
for l in p.stdout:
    try:m=json.loads(l)
    except ValueError:log('raw',l[:200]);continue
    if m['type']=='control_request':
        r=m['request'];q=r['input']['questions'][0];log('QUESTION',r['subtype'],r.get('tool_name'),[o['label'] for o in q['options']])
        send({'type':'control_response','response':{'subtype':'success','request_id':m['request_id'],'response':{'behavior':'allow','updatedInput':{**r['input'],'answers':{q['question']:q['options'][1]['label']}}}}})
    elif m['type']=='assistant':[log('says:',b['text'][:200]) for b in m['message']['content'] if b['type']=='text']
    elif m['type']=='result':
        n+=1;log('turn ended',m['subtype'],m.get('total_cost_usd'))
        if n==1:say('Second message: reply with the word heron.')
        else:p.stdin.close();break
p.kill()

# What it printed on 2026-12-30:
#   B   1.3s QUESTION can_use_tool AskUserQuestion ['Publish it', 'Hold it']
#   B   2.0s says: You chose to hold the image.
#   B   2.0s turn ended success 0.0008716400000000001
#   B   2.7s says: heron
#   B   2.8s turn ended success 0.0009445500000000002
