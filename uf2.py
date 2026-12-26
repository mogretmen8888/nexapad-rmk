import struct,sys
d=open(sys.argv[1],'rb').read()
off,n=struct.unpack_from('<I',d,28)[0],struct.unpack_from('<H',d,44)[0]
pages={}
for i in range(n):
    t,o,_,pa,sz=struct.unpack_from('<5I',d,off+32*i)
    if t==1 and 0x10000000<=pa<0x11000000:
        for k in range(sz): pages.setdefault((pa+k)&~255,bytearray(256))[(pa+k)&255]=d[o+k]
with open(sys.argv[2],'wb') as f:
    for i,a in enumerate(sorted(pages)):
        f.write(struct.pack('<8I',0x0A324655,0x9E5D5157,0x2000,a,256,i,len(pages),0xE48BFF56)+pages[a].ljust(476,b'\0')+struct.pack('<I',0x0AB16F30))
print(len(pages)*256,'bayt')
