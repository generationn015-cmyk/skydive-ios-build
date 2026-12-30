from pathlib import Path
import re
root=Path(__file__).resolve().parent.parent
swift=(root/'Examples/CellUseDemo/LocalWireGuardProfile.swift').read_text(encoding='utf-8-sig')
conf=re.search(r'let config = """(.*?)"""',swift,re.S).group(1)
fields=dict(re.findall(r'^\s*([A-Za-z]+) = (.*?)\s*$',conf,re.M))
assert set(fields)=={'PrivateKey','Address','MTU','PublicKey','AllowedIPs','Endpoint'}
assert fields['AllowedIPs']=='10.7.0.1/32'
assert fields['Address']=='10.7.1.1/32'
assert fields['Endpoint']=='127.0.0.1:51821'
assert fields['MTU']=='1280'
assert r'\(clientPrivate.base64EncodedString())'==fields['PrivateKey']
assert r'\(serverPublic)'==fields['PublicKey']
assert 'DNS' not in conf and '0.0.0.0/0' not in conf and '::/0' not in conf
rust=(root/'Runtime/WireGuardLocal/src/lib.rs').read_text(encoding='utf-8-sig')
assert 'UdpSocket::bind((Ipv4Addr::LOCALHOST,port))' in rust
assert 'const PORT:u16=49152;' in rust
assert 'addr.ip()==Ipv4Addr::LOCALHOST' in rust
assert 'packet[12..16]!=TUNNEL || packet[16..20]!=DEVICE' in rust
assert 'Duration::from_secs(300)' in rust
assert 'println!' not in rust.split('#[cfg(test)]')[0]
print('Static profile and fixed-host routing contract verified; no device test implied.')
