
/worker-data/workspace/github-com-geeknoid-regexity-bff16d3b0da0/target/structural-count-focused/.focused-artifacts/ba17ffbc25a886269600e627fa8d62cd8de00d284f332c32f9c1a8b9223d09a1-vqlmr_2y/focused-f6d8b9bb0affc82d:     file format elf64-x86-64


Disassembly of section .text:

00000000000fa970 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>>:
   fa970:	55                   	push   %rbp
   fa971:	41 57                	push   %r15
   fa973:	41 56                	push   %r14
   fa975:	41 55                	push   %r13
   fa977:	41 54                	push   %r12
   fa979:	53                   	push   %rbx
   fa97a:	48 81 ec 48 01 00 00 	sub    $0x148,%rsp
   fa981:	48 89 74 24 18       	mov    %rsi,0x18(%rsp)
   fa986:	48 89 7c 24 28       	mov    %rdi,0x28(%rsp)
   fa98b:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fa992:	00 00 
   fa994:	48 89 84 24 40 01 00 	mov    %rax,0x140(%rsp)
   fa99b:	00 
   fa99c:	48 c7 44 24 50 ff ff 	movq   $0xffffffffffffffff,0x50(%rsp)
   fa9a3:	ff ff 
   fa9a5:	48 89 54 24 08       	mov    %rdx,0x8(%rsp)
   fa9aa:	48 39 d1             	cmp    %rdx,%rcx
   fa9ad:	0f 87 2f 03 00 00    	ja     face2 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x372>
   fa9b3:	48 89 cd             	mov    %rcx,%rbp
   fa9b6:	48 8b 44 24 28       	mov    0x28(%rsp),%rax
   fa9bb:	0f b6 48 55          	movzbl 0x55(%rax),%ecx
   fa9bf:	4c 8b 70 08          	mov    0x8(%rax),%r14
   fa9c3:	4d 85 f6             	test   %r14,%r14
   fa9c6:	0f 84 4b 03 00 00    	je     fad17 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3a7>
   fa9cc:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   fa9d0:	48 8d 48 50          	lea    0x50(%rax),%rcx
   fa9d4:	48 89 4c 24 40       	mov    %rcx,0x40(%rsp)
   fa9d9:	48 8b 18             	mov    (%rax),%rbx
   fa9dc:	4c 8b 68 18          	mov    0x18(%rax),%r13
   fa9e0:	48 8b 48 10          	mov    0x10(%rax),%rcx
   fa9e4:	48 89 4c 24 48       	mov    %rcx,0x48(%rsp)
   fa9e9:	4c 8b 60 28          	mov    0x28(%rax),%r12
   fa9ed:	4c 8b 78 20          	mov    0x20(%rax),%r15
   fa9f1:	48 c7 44 24 20 00 00 	movq   $0x0,0x20(%rsp)
   fa9f8:	00 00 
   fa9fa:	48 c7 44 24 30 00 00 	movq   $0x0,0x30(%rsp)
   faa01:	00 00 
   faa03:	eb 22                	jmp    faa27 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xb7>
   faa05:	66 66 2e 0f 1f 84 00 	data16 cs nopw 0x0(%rax,%rax,1)
   faa0c:	00 00 00 00 
   faa10:	48 03 6c 24 38       	add    0x38(%rsp),%rbp
   faa15:	b0 01                	mov    $0x1,%al
   faa17:	48 89 44 24 30       	mov    %rax,0x30(%rsp)
   faa1c:	48 3b 6c 24 08       	cmp    0x8(%rsp),%rbp
   faa21:	0f 87 bb 02 00 00    	ja     face2 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x372>
   faa27:	4c 89 f0             	mov    %r14,%rax
   faa2a:	48 8b 4c 24 40       	mov    0x40(%rsp),%rcx
   faa2f:	eb 18                	jmp    faa49 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xd9>
   faa31:	66 66 66 66 66 66 2e 	data16 data16 data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   faa38:	0f 1f 84 00 00 00 00 
   faa3f:	00 
   faa40:	49 8d 0c bf          	lea    (%r15,%rdi,4),%rcx
   faa44:	48 ff c8             	dec    %rax
   faa47:	74 57                	je     faaa0 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x130>
   faa49:	8b 39                	mov    (%rcx),%edi
   faa4b:	49 39 fe             	cmp    %rdi,%r14
   faa4e:	0f 86 8e 03 00 00    	jbe    fade2 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x472>
   faa54:	0f b6 0c 3b          	movzbl (%rbx,%rdi,1),%ecx
   faa58:	83 f9 02             	cmp    $0x2,%ecx
   faa5b:	74 13                	je     faa70 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x100>
   faa5d:	83 f9 04             	cmp    $0x4,%ecx
   faa60:	75 3e                	jne    faaa0 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x130>
   faa62:	49 39 fc             	cmp    %rdi,%r12
   faa65:	77 d9                	ja     faa40 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xd0>
   faa67:	e9 7f 03 00 00       	jmp    fadeb <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x47b>
   faa6c:	0f 1f 40 00          	nopl   0x0(%rax)
   faa70:	49 39 fd             	cmp    %rdi,%r13
   faa73:	0f 86 7e 03 00 00    	jbe    fadf7 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x487>
   faa79:	48 8b 4c 24 48       	mov    0x48(%rsp),%rcx
   faa7e:	83 3c b9 00          	cmpl   $0x0,(%rcx,%rdi,4)
   faa82:	0f 84 98 00 00 00    	je     fab20 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x1b0>
   faa88:	49 39 fc             	cmp    %rdi,%r12
   faa8b:	77 b3                	ja     faa40 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xd0>
   faa8d:	e9 71 03 00 00       	jmp    fae03 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x493>
   faa92:	66 66 66 66 66 2e 0f 	data16 data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   faa99:	1f 84 00 00 00 00 00 
   faaa0:	c7 44 24 14 00 00 00 	movl   $0x0,0x14(%rsp)
   faaa7:	00 
   faaa8:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   faaad:	48 29 e8             	sub    %rbp,%rax
   faab0:	48 83 f8 02          	cmp    $0x2,%rax
   faab4:	0f 82 16 01 00 00    	jb     fabd0 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x260>
   faaba:	48 8b 44 24 18       	mov    0x18(%rsp),%rax
   faabf:	66 81 3c 28 0a 20    	cmpw   $0x200a,(%rax,%rbp,1)
   faac5:	74 11                	je     faad8 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x168>
   faac7:	48 8b 44 24 18       	mov    0x18(%rsp),%rax
   faacc:	66 81 3c 28 20 23    	cmpw   $0x2320,(%rax,%rbp,1)
   faad2:	0f 85 f8 00 00 00    	jne    fabd0 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x260>
   faad8:	48 83 7c 24 50 ff    	cmpq   $0xffffffffffffffff,0x50(%rsp)
   faade:	74 50                	je     fab30 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x1c0>
   faae0:	80 7c 24 14 00       	cmpb   $0x0,0x14(%rsp)
   faae5:	0f 84 a1 00 00 00    	je     fab8c <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x21c>
   faaeb:	48 8d bc 24 c0 00 00 	lea    0xc0(%rsp),%rdi
   faaf2:	00 
   faaf3:	48 8d 74 24 50       	lea    0x50(%rsp),%rsi
   faaf8:	48 8b 54 24 28       	mov    0x28(%rsp),%rdx
   faafd:	48 8b 4c 24 18       	mov    0x18(%rsp),%rcx
   fab02:	4c 8b 44 24 08       	mov    0x8(%rsp),%r8
   fab07:	49 89 e9             	mov    %rbp,%r9
   fab0a:	c5 f8 77             	vzeroupper
   fab0d:	e8 5e c9 ff ff       	call   f7470 <<regexity::helpers::nfa::SpanWorkspace>::find::<true>>
   fab12:	e9 d6 00 00 00       	jmp    fabed <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x27d>
   fab17:	66 0f 1f 84 00 00 00 	nopw   0x0(%rax,%rax,1)
   fab1e:	00 00 
   fab20:	48 85 ed             	test   %rbp,%rbp
   fab23:	0f 84 8c 00 00 00    	je     fabb5 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x245>
   fab29:	31 c0                	xor    %eax,%eax
   fab2b:	e9 b5 00 00 00       	jmp    fabe5 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x275>
   fab30:	48 8d bc 24 d8 00 00 	lea    0xd8(%rsp),%rdi
   fab37:	00 
   fab38:	4c 89 f6             	mov    %r14,%rsi
   fab3b:	ff 15 cf 7b 17 00    	call   *0x177bcf(%rip)        # 272710 <_DYNAMIC+0x4b0>
   fab41:	48 8b 84 24 38 01 00 	mov    0x138(%rsp),%rax
   fab48:	00 
   fab49:	48 89 84 24 b0 00 00 	mov    %rax,0xb0(%rsp)
   fab50:	00 
   fab51:	c5 fc 10 84 24 d8 00 	vmovups 0xd8(%rsp),%ymm0
   fab58:	00 00 
   fab5a:	c5 fc 10 8c 24 f8 00 	vmovups 0xf8(%rsp),%ymm1
   fab61:	00 00 
   fab63:	c5 fc 10 94 24 18 01 	vmovups 0x118(%rsp),%ymm2
   fab6a:	00 00 
   fab6c:	c5 fc 11 94 24 90 00 	vmovups %ymm2,0x90(%rsp)
   fab73:	00 00 
   fab75:	c5 fc 11 4c 24 70    	vmovups %ymm1,0x70(%rsp)
   fab7b:	c5 fc 11 44 24 50    	vmovups %ymm0,0x50(%rsp)
   fab81:	80 7c 24 14 00       	cmpb   $0x0,0x14(%rsp)
   fab86:	0f 85 5f ff ff ff    	jne    faaeb <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x17b>
   fab8c:	48 8d bc 24 c0 00 00 	lea    0xc0(%rsp),%rdi
   fab93:	00 
   fab94:	48 8d 74 24 50       	lea    0x50(%rsp),%rsi
   fab99:	48 8b 54 24 28       	mov    0x28(%rsp),%rdx
   fab9e:	48 8b 4c 24 18       	mov    0x18(%rsp),%rcx
   faba3:	4c 8b 44 24 08       	mov    0x8(%rsp),%r8
   faba8:	49 89 e9             	mov    %rbp,%r9
   fabab:	c5 f8 77             	vzeroupper
   fabae:	e8 5d c0 ff ff       	call   f6c10 <<regexity::helpers::nfa::SpanWorkspace>::find::<false>>
   fabb3:	eb 38                	jmp    fabed <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x27d>
   fabb5:	b0 01                	mov    $0x1,%al
   fabb7:	89 44 24 14          	mov    %eax,0x14(%rsp)
   fabbb:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fabc0:	48 29 e8             	sub    %rbp,%rax
   fabc3:	48 83 f8 02          	cmp    $0x2,%rax
   fabc7:	0f 83 ed fe ff ff    	jae    faaba <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x14a>
   fabcd:	0f 1f 00             	nopl   (%rax)
   fabd0:	48 89 ac 24 c8 00 00 	mov    %rbp,0xc8(%rsp)
   fabd7:	00 
   fabd8:	48 89 ac 24 d0 00 00 	mov    %rbp,0xd0(%rsp)
   fabdf:	00 
   fabe0:	b8 01 00 00 00       	mov    $0x1,%eax
   fabe5:	48 89 84 24 c0 00 00 	mov    %rax,0xc0(%rsp)
   fabec:	00 
   fabed:	83 bc 24 c0 00 00 00 	cmpl   $0x1,0xc0(%rsp)
   fabf4:	01 
   fabf5:	0f 85 30 01 00 00    	jne    fad2b <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3bb>
   fabfb:	48 8b 84 24 c8 00 00 	mov    0xc8(%rsp),%rax
   fac02:	00 
   fac03:	48 8b ac 24 d0 00 00 	mov    0xd0(%rsp),%rbp
   fac0a:	00 
   fac0b:	48 39 e8             	cmp    %rbp,%rax
   fac0e:	75 5f                	jne    fac6f <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x2ff>
   fac10:	48 8b 54 24 38       	mov    0x38(%rsp),%rdx
   fac15:	48 39 c2             	cmp    %rax,%rdx
   fac18:	0f 94 c1             	sete   %cl
   fac1b:	84 4c 24 30          	test   %cl,0x30(%rsp)
   fac1f:	74 65                	je     fac86 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x316>
   fac21:	48 3b 54 24 08       	cmp    0x8(%rsp),%rdx
   fac26:	0f 83 ff 00 00 00    	jae    fad2b <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3bb>
   fac2c:	bd 01 00 00 00       	mov    $0x1,%ebp
   fac31:	80 7c 24 07 00       	cmpb   $0x0,0x7(%rsp)
   fac36:	0f 84 d4 fd ff ff    	je     faa10 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xa0>
   fac3c:	48 8b 44 24 18       	mov    0x18(%rsp),%rax
   fac41:	48 8b 4c 24 38       	mov    0x38(%rsp),%rcx
   fac46:	0f b6 04 08          	movzbl (%rax,%rcx,1),%eax
   fac4a:	84 c0                	test   %al,%al
   fac4c:	0f 89 be fd ff ff    	jns    faa10 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xa0>
   fac52:	bd 04 00 00 00       	mov    $0x4,%ebp
   fac57:	3c ef                	cmp    $0xef,%al
   fac59:	0f 87 b1 fd ff ff    	ja     faa10 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xa0>
   fac5f:	3c e0                	cmp    $0xe0,%al
   fac61:	bd 02 00 00 00       	mov    $0x2,%ebp
   fac66:	48 83 dd ff          	sbb    $0xffffffffffffffff,%rbp
   fac6a:	e9 a1 fd ff ff       	jmp    faa10 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xa0>
   fac6f:	48 ff 44 24 20       	incq   0x20(%rsp)
   fac74:	48 89 e8             	mov    %rbp,%rax
   fac77:	48 8b 4c 24 08       	mov    0x8(%rsp),%rcx
   fac7c:	48 39 cd             	cmp    %rcx,%rbp
   fac7f:	76 4c                	jbe    faccd <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x35d>
   fac81:	e9 a5 00 00 00       	jmp    fad2b <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3bb>
   fac86:	48 ff 44 24 20       	incq   0x20(%rsp)
   fac8b:	48 3b 44 24 08       	cmp    0x8(%rsp),%rax
   fac90:	0f 83 95 00 00 00    	jae    fad2b <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3bb>
   fac96:	bd 01 00 00 00       	mov    $0x1,%ebp
   fac9b:	80 7c 24 07 00       	cmpb   $0x0,0x7(%rsp)
   faca0:	74 23                	je     facc5 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x355>
   faca2:	48 8b 4c 24 18       	mov    0x18(%rsp),%rcx
   faca7:	0f b6 0c 01          	movzbl (%rcx,%rax,1),%ecx
   facab:	84 c9                	test   %cl,%cl
   facad:	79 16                	jns    facc5 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x355>
   facaf:	bd 04 00 00 00       	mov    $0x4,%ebp
   facb4:	80 f9 ef             	cmp    $0xef,%cl
   facb7:	77 0c                	ja     facc5 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x355>
   facb9:	80 f9 e0             	cmp    $0xe0,%cl
   facbc:	bd 02 00 00 00       	mov    $0x2,%ebp
   facc1:	48 83 dd ff          	sbb    $0xffffffffffffffff,%rbp
   facc5:	48 01 c5             	add    %rax,%rbp
   facc8:	48 8b 4c 24 08       	mov    0x8(%rsp),%rcx
   faccd:	b2 01                	mov    $0x1,%dl
   faccf:	48 89 54 24 30       	mov    %rdx,0x30(%rsp)
   facd4:	48 89 44 24 38       	mov    %rax,0x38(%rsp)
   facd9:	48 39 cd             	cmp    %rcx,%rbp
   facdc:	0f 86 45 fd ff ff    	jbe    faa27 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0xb7>
   face2:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   face9:	00 00 
   faceb:	48 3b 84 24 40 01 00 	cmp    0x140(%rsp),%rax
   facf2:	00 
   facf3:	0f 85 5c 01 00 00    	jne    fae55 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4e5>
   facf9:	48 8d 3d 3d 13 f5 ff 	lea    -0xaecc3(%rip),%rdi        # 4c03d <regexity_focused_instructions::__regexity_focused::__regexity_focusedspanonly::__regexity_focusedspanonly::TAGS+0x1062>
   fad00:	48 8d 15 11 ff 14 00 	lea    0x14ff11(%rip),%rdx        # 24ac18 <__frame_dummy_init_array_entry+0x6d8>
   fad07:	be 53 00 00 00       	mov    $0x53,%esi
   fad0c:	ff 15 6e 79 17 00    	call   *0x17796e(%rip)        # 272680 <_DYNAMIC+0x420>
   fad12:	e9 12 01 00 00       	jmp    fae29 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4b9>
   fad17:	48 83 7c 24 08 00    	cmpq   $0x0,0x8(%rsp)
   fad1d:	0f 94 c0             	sete   %al
   fad20:	08 c8                	or     %cl,%al
   fad22:	48 c7 44 24 20 00 00 	movq   $0x0,0x20(%rsp)
   fad29:	00 00 
   fad2b:	48 8b 74 24 50       	mov    0x50(%rsp),%rsi
   fad30:	48 83 fe ff          	cmp    $0xffffffffffffffff,%rsi
   fad34:	74 7e                	je     fadb4 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x444>
   fad36:	48 85 f6             	test   %rsi,%rsi
   fad39:	74 13                	je     fad4e <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3de>
   fad3b:	48 8b 7c 24 58       	mov    0x58(%rsp),%rdi
   fad40:	48 01 f6             	add    %rsi,%rsi
   fad43:	ba 02 00 00 00       	mov    $0x2,%edx
   fad48:	ff 15 52 77 17 00    	call   *0x177752(%rip)        # 2724a0 <_DYNAMIC+0x240>
   fad4e:	48 8b 74 24 68       	mov    0x68(%rsp),%rsi
   fad53:	48 85 f6             	test   %rsi,%rsi
   fad56:	74 14                	je     fad6c <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x3fc>
   fad58:	48 8b 7c 24 70       	mov    0x70(%rsp),%rdi
   fad5d:	48 c1 e6 04          	shl    $0x4,%rsi
   fad61:	ba 08 00 00 00       	mov    $0x8,%edx
   fad66:	ff 15 34 77 17 00    	call   *0x177734(%rip)        # 2724a0 <_DYNAMIC+0x240>
   fad6c:	48 8b b4 24 80 00 00 	mov    0x80(%rsp),%rsi
   fad73:	00 
   fad74:	48 85 f6             	test   %rsi,%rsi
   fad77:	74 17                	je     fad90 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x420>
   fad79:	48 8b bc 24 88 00 00 	mov    0x88(%rsp),%rdi
   fad80:	00 
   fad81:	48 c1 e6 04          	shl    $0x4,%rsi
   fad85:	ba 08 00 00 00       	mov    $0x8,%edx
   fad8a:	ff 15 10 77 17 00    	call   *0x177710(%rip)        # 2724a0 <_DYNAMIC+0x240>
   fad90:	48 8b b4 24 98 00 00 	mov    0x98(%rsp),%rsi
   fad97:	00 
   fad98:	48 85 f6             	test   %rsi,%rsi
   fad9b:	74 17                	je     fadb4 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x444>
   fad9d:	48 8b bc 24 a0 00 00 	mov    0xa0(%rsp),%rdi
   fada4:	00 
   fada5:	48 c1 e6 04          	shl    $0x4,%rsi
   fada9:	ba 08 00 00 00       	mov    $0x8,%edx
   fadae:	ff 15 ec 76 17 00    	call   *0x1776ec(%rip)        # 2724a0 <_DYNAMIC+0x240>
   fadb4:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fadbb:	00 00 
   fadbd:	48 3b 84 24 40 01 00 	cmp    0x140(%rsp),%rax
   fadc4:	00 
   fadc5:	0f 85 8a 00 00 00    	jne    fae55 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4e5>
   fadcb:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   fadd0:	48 81 c4 48 01 00 00 	add    $0x148,%rsp
   fadd7:	5b                   	pop    %rbx
   fadd8:	41 5c                	pop    %r12
   fadda:	41 5d                	pop    %r13
   faddc:	41 5e                	pop    %r14
   fadde:	41 5f                	pop    %r15
   fade0:	5d                   	pop    %rbp
   fade1:	c3                   	ret
   fade2:	48 8d 15 9f 00 15 00 	lea    0x15009f(%rip),%rdx        # 24ae88 <__frame_dummy_init_array_entry+0x948>
   fade9:	eb 22                	jmp    fae0d <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x49d>
   fadeb:	4d 89 e6             	mov    %r12,%r14
   fadee:	48 8d 15 ab 00 15 00 	lea    0x1500ab(%rip),%rdx        # 24aea0 <__frame_dummy_init_array_entry+0x960>
   fadf5:	eb 16                	jmp    fae0d <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x49d>
   fadf7:	4d 89 ee             	mov    %r13,%r14
   fadfa:	48 8d 15 b7 00 15 00 	lea    0x1500b7(%rip),%rdx        # 24aeb8 <__frame_dummy_init_array_entry+0x978>
   fae01:	eb 0a                	jmp    fae0d <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x49d>
   fae03:	4d 89 e6             	mov    %r12,%r14
   fae06:	48 8d 15 c3 00 15 00 	lea    0x1500c3(%rip),%rdx        # 24aed0 <__frame_dummy_init_array_entry+0x990>
   fae0d:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fae14:	00 00 
   fae16:	48 3b 84 24 40 01 00 	cmp    0x140(%rsp),%rax
   fae1d:	00 
   fae1e:	75 35                	jne    fae55 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4e5>
   fae20:	4c 89 f6             	mov    %r14,%rsi
   fae23:	ff 15 ef 76 17 00    	call   *0x1776ef(%rip)        # 272518 <_DYNAMIC+0x2b8>
   fae29:	0f 0b                	ud2
   fae2b:	eb 00                	jmp    fae2d <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4bd>
   fae2d:	48 89 c3             	mov    %rax,%rbx
   fae30:	48 8d 7c 24 50       	lea    0x50(%rsp),%rdi
   fae35:	e8 06 cf ff ff       	call   f7d40 <core::ptr::drop_glue::<core::option::Option<regexity::helpers::nfa::SpanWorkspace>>>
   fae3a:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fae41:	00 00 
   fae43:	48 3b 84 24 40 01 00 	cmp    0x140(%rsp),%rax
   fae4a:	00 
   fae4b:	75 08                	jne    fae55 <regexity::helpers::search::count_prepared_spans_indexed::<true, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}, regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::compact_count_spans<regexity_focused_instructions::__regexity_focused::__regexity_focusedlong::count::{closure#1}>::{closure#0}>+0x4e5>
   fae4d:	48 89 df             	mov    %rbx,%rdi
   fae50:	e8 9b e6 14 00       	call   2494f0 <_Unwind_Resume@plt>
   fae55:	e8 a6 e6 14 00       	call   249500 <__stack_chk_fail@plt>
   fae5a:	cc                   	int3
   fae5b:	cc                   	int3
   fae5c:	cc                   	int3
   fae5d:	cc                   	int3
   fae5e:	cc                   	int3
   fae5f:	cc                   	int3

00000000000fae60 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>>:
   fae60:	41 56                	push   %r14
   fae62:	53                   	push   %rbx
   fae63:	48 83 ec 28          	sub    $0x28,%rsp
   fae67:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fae6e:	00 00 
   fae70:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   fae75:	48 01 d6             	add    %rdx,%rsi
   fae78:	72 61                	jb     faedb <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>+0x7b>
   fae7a:	49 89 c8             	mov    %rcx,%r8
   fae7d:	48 89 fb             	mov    %rdi,%rbx
   fae80:	48 8b 07             	mov    (%rdi),%rax
   fae83:	48 8d 0c 00          	lea    (%rax,%rax,1),%rcx
   fae87:	48 39 ce             	cmp    %rcx,%rsi
   fae8a:	48 0f 47 ce          	cmova  %rsi,%rcx
   fae8e:	48 83 f9 05          	cmp    $0x5,%rcx
   fae92:	41 be 04 00 00 00    	mov    $0x4,%r14d
   fae98:	4c 0f 43 f1          	cmovae %rcx,%r14
   fae9c:	48 8b 57 08          	mov    0x8(%rdi),%rdx
   faea0:	48 8d 7c 24 08       	lea    0x8(%rsp),%rdi
   faea5:	48 89 c6             	mov    %rax,%rsi
   faea8:	4c 89 f1             	mov    %r14,%rcx
   faeab:	e8 10 47 00 00       	call   ff5c0 <<alloc::raw_vec::RawVecInner>::finish_grow>
   faeb0:	83 7c 24 08 01       	cmpl   $0x1,0x8(%rsp)
   faeb5:	74 3c                	je     faef3 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>+0x93>
   faeb7:	48 8b 44 24 10       	mov    0x10(%rsp),%rax
   faebc:	48 89 43 08          	mov    %rax,0x8(%rbx)
   faec0:	4c 89 33             	mov    %r14,(%rbx)
   faec3:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   faeca:	00 00 
   faecc:	48 3b 44 24 20       	cmp    0x20(%rsp),%rax
   faed1:	75 3a                	jne    faf0d <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>+0xad>
   faed3:	48 83 c4 28          	add    $0x28,%rsp
   faed7:	5b                   	pop    %rbx
   faed8:	41 5e                	pop    %r14
   faeda:	c3                   	ret
   faedb:	31 ff                	xor    %edi,%edi
   faedd:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   faee4:	00 00 
   faee6:	48 3b 44 24 20       	cmp    0x20(%rsp),%rax
   faeeb:	75 20                	jne    faf0d <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>+0xad>
   faeed:	ff 15 e5 75 17 00    	call   *0x1775e5(%rip)        # 2724d8 <_DYNAMIC+0x278>
   faef3:	48 8b 7c 24 10       	mov    0x10(%rsp),%rdi
   faef8:	48 8b 74 24 18       	mov    0x18(%rsp),%rsi
   faefd:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   faf04:	00 00 
   faf06:	48 3b 44 24 20       	cmp    0x20(%rsp),%rax
   faf0b:	74 e0                	je     faeed <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>+0x8d>
   faf0d:	e8 ee e5 14 00       	call   249500 <__stack_chk_fail@plt>
   faf12:	cc                   	int3
   faf13:	cc                   	int3
   faf14:	cc                   	int3
   faf15:	cc                   	int3
   faf16:	cc                   	int3
   faf17:	cc                   	int3
   faf18:	cc                   	int3
   faf19:	cc                   	int3
   faf1a:	cc                   	int3
   faf1b:	cc                   	int3
   faf1c:	cc                   	int3
   faf1d:	cc                   	int3
   faf1e:	cc                   	int3
   faf1f:	cc                   	int3

00000000000faf20 <<core::ops::range::Range<usize> as core::iter::traits::double_ended::DoubleEndedIterator>::try_rfold::<(), core::iter::traits::double_ended::DoubleEndedIterator::rfind::check<usize, regexity::helpers::unicode::prev_char_boundary::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<usize>>>:
   faf20:	48 89 f9             	mov    %rdi,%rcx
   faf23:	4c 8b 0f             	mov    (%rdi),%r9
   faf26:	48 8b 7f 08          	mov    0x8(%rdi),%rdi
   faf2a:	48 ff cf             	dec    %rdi
   faf2d:	31 c0                	xor    %eax,%eax
   faf2f:	90                   	nop
   faf30:	4c 8d 47 01          	lea    0x1(%rdi),%r8
   faf34:	4d 39 c1             	cmp    %r8,%r9
   faf37:	73 22                	jae    faf5b <<core::ops::range::Range<usize> as core::iter::traits::double_ended::DoubleEndedIterator>::try_rfold::<(), core::iter::traits::double_ended::DoubleEndedIterator::rfind::check<usize, regexity::helpers::unicode::prev_char_boundary::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<usize>>+0x3b>
   faf39:	48 89 79 08          	mov    %rdi,0x8(%rcx)
   faf3d:	48 39 d7             	cmp    %rdx,%rdi
   faf40:	73 1d                	jae    faf5f <<core::ops::range::Range<usize> as core::iter::traits::double_ended::DoubleEndedIterator>::try_rfold::<(), core::iter::traits::double_ended::DoubleEndedIterator::rfind::check<usize, regexity::helpers::unicode::prev_char_boundary::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<usize>>+0x3f>
   faf42:	4c 8d 47 ff          	lea    -0x1(%rdi),%r8
   faf46:	80 3c 3e c0          	cmpb   $0xc0,(%rsi,%rdi,1)
   faf4a:	4c 89 c7             	mov    %r8,%rdi
   faf4d:	7c e1                	jl     faf30 <<core::ops::range::Range<usize> as core::iter::traits::double_ended::DoubleEndedIterator>::try_rfold::<(), core::iter::traits::double_ended::DoubleEndedIterator::rfind::check<usize, regexity::helpers::unicode::prev_char_boundary::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<usize>>+0x10>
   faf4f:	49 ff c0             	inc    %r8
   faf52:	b8 01 00 00 00       	mov    $0x1,%eax
   faf57:	4c 89 c2             	mov    %r8,%rdx
   faf5a:	c3                   	ret
   faf5b:	4c 89 c2             	mov    %r8,%rdx
   faf5e:	c3                   	ret
   faf5f:	50                   	push   %rax
   faf60:	48 8d 05 11 fd 14 00 	lea    0x14fd11(%rip),%rax        # 24ac78 <__frame_dummy_init_array_entry+0x738>
   faf67:	48 89 d6             	mov    %rdx,%rsi
   faf6a:	48 89 c2             	mov    %rax,%rdx
   faf6d:	ff 15 a5 75 17 00    	call   *0x1775a5(%rip)        # 272518 <_DYNAMIC+0x2b8>
   faf73:	cc                   	int3
   faf74:	cc                   	int3
   faf75:	cc                   	int3
   faf76:	cc                   	int3
   faf77:	cc                   	int3
   faf78:	cc                   	int3
   faf79:	cc                   	int3
   faf7a:	cc                   	int3
   faf7b:	cc                   	int3
   faf7c:	cc                   	int3
   faf7d:	cc                   	int3
   faf7e:	cc                   	int3
   faf7f:	cc                   	int3

00000000000faf80 <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}>:
   faf80:	53                   	push   %rbx
   faf81:	48 83 ec 70          	sub    $0x70,%rsp
   faf85:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   faf8c:	00 00 
   faf8e:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   faf93:	48 8b 07             	mov    (%rdi),%rax
   faf96:	48 8b 18             	mov    (%rax),%rbx
   faf99:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fafa0:	48 85 db             	test   %rbx,%rbx
   fafa3:	74 58                	je     faffd <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x7d>
   fafa5:	48 8d 35 ba 10 f5 ff 	lea    -0xaef46(%rip),%rsi        # 4c066 <regexity_focused_instructions::__regexity_focused::__regexity_focusedspanonly::__regexity_focusedspanonly::TAGS+0x108b>
   fafac:	48 89 e7             	mov    %rsp,%rdi
   fafaf:	ba 01 00 00 00       	mov    $0x1,%edx
   fafb4:	31 c9                	xor    %ecx,%ecx
   fafb6:	ff 15 5c 77 17 00    	call   *0x17775c(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fafbc:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fafc1:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fafc5:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fafca:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fafd0:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fafd6:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fafdb:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fafe0:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fafe4:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fafeb:	00 00 
   fafed:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   faff2:	75 26                	jne    fb01a <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   faff4:	48 83 c4 70          	add    $0x70,%rsp
   faff8:	5b                   	pop    %rbx
   faff9:	c5 f8 77             	vzeroupper
   faffc:	c3                   	ret
   faffd:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb004:	00 00 
   fb006:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb00b:	75 0d                	jne    fb01a <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   fb00d:	48 8d 3d ec fb 14 00 	lea    0x14fbec(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb014:	ff 15 2e 75 17 00    	call   *0x17752e(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb01a:	c5 f8 77             	vzeroupper
   fb01d:	e8 de e4 14 00       	call   249500 <__stack_chk_fail@plt>
   fb022:	cc                   	int3
   fb023:	cc                   	int3
   fb024:	cc                   	int3
   fb025:	cc                   	int3
   fb026:	cc                   	int3
   fb027:	cc                   	int3
   fb028:	cc                   	int3
   fb029:	cc                   	int3
   fb02a:	cc                   	int3
   fb02b:	cc                   	int3
   fb02c:	cc                   	int3
   fb02d:	cc                   	int3
   fb02e:	cc                   	int3
   fb02f:	cc                   	int3

00000000000fb030 <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}>:
   fb030:	53                   	push   %rbx
   fb031:	48 83 ec 70          	sub    $0x70,%rsp
   fb035:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb03c:	00 00 
   fb03e:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   fb043:	48 8b 07             	mov    (%rdi),%rax
   fb046:	48 8b 18             	mov    (%rax),%rbx
   fb049:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fb050:	48 85 db             	test   %rbx,%rbx
   fb053:	74 58                	je     fb0ad <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x7d>
   fb055:	48 8d 35 0c 10 f5 ff 	lea    -0xaeff4(%rip),%rsi        # 4c068 <regexity_focused_instructions::__regexity_focused::__regexity_focusedspanonly::__regexity_focusedspanonly::TAGS+0x108d>
   fb05c:	48 89 e7             	mov    %rsp,%rdi
   fb05f:	ba 01 00 00 00       	mov    $0x1,%edx
   fb064:	31 c9                	xor    %ecx,%ecx
   fb066:	ff 15 ac 76 17 00    	call   *0x1776ac(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fb06c:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fb071:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fb075:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fb07a:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fb080:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fb086:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fb08b:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fb090:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fb094:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb09b:	00 00 
   fb09d:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb0a2:	75 26                	jne    fb0ca <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   fb0a4:	48 83 c4 70          	add    $0x70,%rsp
   fb0a8:	5b                   	pop    %rbx
   fb0a9:	c5 f8 77             	vzeroupper
   fb0ac:	c3                   	ret
   fb0ad:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb0b4:	00 00 
   fb0b6:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb0bb:	75 0d                	jne    fb0ca <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   fb0bd:	48 8d 3d 3c fb 14 00 	lea    0x14fb3c(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb0c4:	ff 15 7e 74 17 00    	call   *0x17747e(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb0ca:	c5 f8 77             	vzeroupper
   fb0cd:	e8 2e e4 14 00       	call   249500 <__stack_chk_fail@plt>
   fb0d2:	cc                   	int3
   fb0d3:	cc                   	int3
   fb0d4:	cc                   	int3
   fb0d5:	cc                   	int3
   fb0d6:	cc                   	int3
   fb0d7:	cc                   	int3
   fb0d8:	cc                   	int3
   fb0d9:	cc                   	int3
   fb0da:	cc                   	int3
   fb0db:	cc                   	int3
   fb0dc:	cc                   	int3
   fb0dd:	cc                   	int3
   fb0de:	cc                   	int3
   fb0df:	cc                   	int3

00000000000fb0e0 <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}>:
   fb0e0:	53                   	push   %rbx
   fb0e1:	48 83 ec 70          	sub    $0x70,%rsp
   fb0e5:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb0ec:	00 00 
   fb0ee:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   fb0f3:	48 8b 07             	mov    (%rdi),%rax
   fb0f6:	48 8b 18             	mov    (%rax),%rbx
   fb0f9:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fb100:	48 85 db             	test   %rbx,%rbx
   fb103:	74 58                	je     fb15d <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x7d>
   fb105:	48 8d 35 10 c6 f4 ff 	lea    -0xb39f0(%rip),%rsi        # 4771c <GCC_except_table142+0x6fe4>
   fb10c:	48 89 e7             	mov    %rsp,%rdi
   fb10f:	ba 02 00 00 00       	mov    $0x2,%edx
   fb114:	31 c9                	xor    %ecx,%ecx
   fb116:	ff 15 fc 75 17 00    	call   *0x1775fc(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fb11c:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fb121:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fb125:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fb12a:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fb130:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fb136:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fb13b:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fb140:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fb144:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb14b:	00 00 
   fb14d:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb152:	75 26                	jne    fb17a <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   fb154:	48 83 c4 70          	add    $0x70,%rsp
   fb158:	5b                   	pop    %rbx
   fb159:	c5 f8 77             	vzeroupper
   fb15c:	c3                   	ret
   fb15d:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb164:	00 00 
   fb166:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb16b:	75 0d                	jne    fb17a <<std::sync::once::Once>::call_once_force::<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0}+0x9a>
   fb16d:	48 8d 3d 8c fa 14 00 	lea    0x14fa8c(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb174:	ff 15 ce 73 17 00    	call   *0x1773ce(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb17a:	c5 f8 77             	vzeroupper
   fb17d:	e8 7e e3 14 00       	call   249500 <__stack_chk_fail@plt>
   fb182:	cc                   	int3
   fb183:	cc                   	int3
   fb184:	cc                   	int3
   fb185:	cc                   	int3
   fb186:	cc                   	int3
   fb187:	cc                   	int3
   fb188:	cc                   	int3
   fb189:	cc                   	int3
   fb18a:	cc                   	int3
   fb18b:	cc                   	int3
   fb18c:	cc                   	int3
   fb18d:	cc                   	int3
   fb18e:	cc                   	int3
   fb18f:	cc                   	int3

00000000000fb190 <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}>:
   fb190:	53                   	push   %rbx
   fb191:	48 83 ec 70          	sub    $0x70,%rsp
   fb195:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb19c:	00 00 
   fb19e:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   fb1a3:	48 8b 07             	mov    (%rdi),%rax
   fb1a6:	48 8b 18             	mov    (%rax),%rbx
   fb1a9:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fb1b0:	48 85 db             	test   %rbx,%rbx
   fb1b3:	74 58                	je     fb20d <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x7d>
   fb1b5:	48 8d 35 aa 0e f5 ff 	lea    -0xaf156(%rip),%rsi        # 4c066 <regexity_focused_instructions::__regexity_focused::__regexity_focusedspanonly::__regexity_focusedspanonly::TAGS+0x108b>
   fb1bc:	48 89 e7             	mov    %rsp,%rdi
   fb1bf:	ba 01 00 00 00       	mov    $0x1,%edx
   fb1c4:	31 c9                	xor    %ecx,%ecx
   fb1c6:	ff 15 4c 75 17 00    	call   *0x17754c(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fb1cc:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fb1d1:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fb1d5:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fb1da:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fb1e0:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fb1e6:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fb1eb:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fb1f0:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fb1f4:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb1fb:	00 00 
   fb1fd:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb202:	75 26                	jne    fb22a <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb204:	48 83 c4 70          	add    $0x70,%rsp
   fb208:	5b                   	pop    %rbx
   fb209:	c5 f8 77             	vzeroupper
   fb20c:	c3                   	ret
   fb20d:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb214:	00 00 
   fb216:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb21b:	75 0d                	jne    fb22a <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_21::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb21d:	48 8d 3d dc f9 14 00 	lea    0x14f9dc(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb224:	ff 15 1e 73 17 00    	call   *0x17731e(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb22a:	c5 f8 77             	vzeroupper
   fb22d:	e8 ce e2 14 00       	call   249500 <__stack_chk_fail@plt>
   fb232:	cc                   	int3
   fb233:	cc                   	int3
   fb234:	cc                   	int3
   fb235:	cc                   	int3
   fb236:	cc                   	int3
   fb237:	cc                   	int3
   fb238:	cc                   	int3
   fb239:	cc                   	int3
   fb23a:	cc                   	int3
   fb23b:	cc                   	int3
   fb23c:	cc                   	int3
   fb23d:	cc                   	int3
   fb23e:	cc                   	int3
   fb23f:	cc                   	int3

00000000000fb240 <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}>:
   fb240:	53                   	push   %rbx
   fb241:	48 83 ec 70          	sub    $0x70,%rsp
   fb245:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb24c:	00 00 
   fb24e:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   fb253:	48 8b 07             	mov    (%rdi),%rax
   fb256:	48 8b 18             	mov    (%rax),%rbx
   fb259:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fb260:	48 85 db             	test   %rbx,%rbx
   fb263:	74 58                	je     fb2bd <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x7d>
   fb265:	48 8d 35 fc 0d f5 ff 	lea    -0xaf204(%rip),%rsi        # 4c068 <regexity_focused_instructions::__regexity_focused::__regexity_focusedspanonly::__regexity_focusedspanonly::TAGS+0x108d>
   fb26c:	48 89 e7             	mov    %rsp,%rdi
   fb26f:	ba 01 00 00 00       	mov    $0x1,%edx
   fb274:	31 c9                	xor    %ecx,%ecx
   fb276:	ff 15 9c 74 17 00    	call   *0x17749c(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fb27c:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fb281:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fb285:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fb28a:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fb290:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fb296:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fb29b:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fb2a0:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fb2a4:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb2ab:	00 00 
   fb2ad:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb2b2:	75 26                	jne    fb2da <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb2b4:	48 83 c4 70          	add    $0x70,%rsp
   fb2b8:	5b                   	pop    %rbx
   fb2b9:	c5 f8 77             	vzeroupper
   fb2bc:	c3                   	ret
   fb2bd:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb2c4:	00 00 
   fb2c6:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb2cb:	75 0d                	jne    fb2da <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_37::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb2cd:	48 8d 3d 2c f9 14 00 	lea    0x14f92c(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb2d4:	ff 15 6e 72 17 00    	call   *0x17726e(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb2da:	c5 f8 77             	vzeroupper
   fb2dd:	e8 1e e2 14 00       	call   249500 <__stack_chk_fail@plt>
   fb2e2:	cc                   	int3
   fb2e3:	cc                   	int3
   fb2e4:	cc                   	int3
   fb2e5:	cc                   	int3
   fb2e6:	cc                   	int3
   fb2e7:	cc                   	int3
   fb2e8:	cc                   	int3
   fb2e9:	cc                   	int3
   fb2ea:	cc                   	int3
   fb2eb:	cc                   	int3
   fb2ec:	cc                   	int3
   fb2ed:	cc                   	int3
   fb2ee:	cc                   	int3
   fb2ef:	cc                   	int3

00000000000fb2f0 <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}>:
   fb2f0:	53                   	push   %rbx
   fb2f1:	48 83 ec 70          	sub    $0x70,%rsp
   fb2f5:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb2fc:	00 00 
   fb2fe:	48 89 44 24 68       	mov    %rax,0x68(%rsp)
   fb303:	48 8b 07             	mov    (%rdi),%rax
   fb306:	48 8b 18             	mov    (%rax),%rbx
   fb309:	48 c7 00 00 00 00 00 	movq   $0x0,(%rax)
   fb310:	48 85 db             	test   %rbx,%rbx
   fb313:	74 58                	je     fb36d <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x7d>
   fb315:	48 8d 35 00 c4 f4 ff 	lea    -0xb3c00(%rip),%rsi        # 4771c <GCC_except_table142+0x6fe4>
   fb31c:	48 89 e7             	mov    %rsp,%rdi
   fb31f:	ba 02 00 00 00       	mov    $0x2,%edx
   fb324:	31 c9                	xor    %ecx,%ecx
   fb326:	ff 15 ec 73 17 00    	call   *0x1773ec(%rip)        # 272718 <_DYNAMIC+0x4b8>
   fb32c:	48 8b 44 24 60       	mov    0x60(%rsp),%rax
   fb331:	48 89 43 60          	mov    %rax,0x60(%rbx)
   fb335:	c5 fc 10 04 24       	vmovups (%rsp),%ymm0
   fb33a:	c5 fc 10 4c 24 20    	vmovups 0x20(%rsp),%ymm1
   fb340:	c5 fc 10 54 24 40    	vmovups 0x40(%rsp),%ymm2
   fb346:	c5 fc 11 53 40       	vmovups %ymm2,0x40(%rbx)
   fb34b:	c5 fc 11 4b 20       	vmovups %ymm1,0x20(%rbx)
   fb350:	c5 fc 11 03          	vmovups %ymm0,(%rbx)
   fb354:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb35b:	00 00 
   fb35d:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb362:	75 26                	jne    fb38a <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb364:	48 83 c4 70          	add    $0x70,%rsp
   fb368:	5b                   	pop    %rbx
   fb369:	c5 f8 77             	vzeroupper
   fb36c:	c3                   	ret
   fb36d:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb374:	00 00 
   fb376:	48 3b 44 24 68       	cmp    0x68(%rsp),%rax
   fb37b:	75 0d                	jne    fb38a <<<std::sync::once::Once>::call_once_force<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::initialize<<std::sync::once_lock::OnceLock<regexity::helpers::simd::range_scanner::RangeScanner>>::get_or_init<regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::scanner_3::{closure#0}>::{closure#0}, !>::{closure#0}>::{closure#0} as core::ops::function::FnOnce<(&std::sync::once::OnceState,)>>::call_once::{shim:vtable#0}+0x9a>
   fb37d:	48 8d 3d 7c f8 14 00 	lea    0x14f87c(%rip),%rdi        # 24ac00 <__frame_dummy_init_array_entry+0x6c0>
   fb384:	ff 15 be 71 17 00    	call   *0x1771be(%rip)        # 272548 <_DYNAMIC+0x2e8>
   fb38a:	c5 f8 77             	vzeroupper
   fb38d:	e8 6e e1 14 00       	call   249500 <__stack_chk_fail@plt>
   fb392:	cc                   	int3
   fb393:	cc                   	int3
   fb394:	cc                   	int3
   fb395:	cc                   	int3
   fb396:	cc                   	int3
   fb397:	cc                   	int3
   fb398:	cc                   	int3
   fb399:	cc                   	int3
   fb39a:	cc                   	int3
   fb39b:	cc                   	int3
   fb39c:	cc                   	int3
   fb39d:	cc                   	int3
   fb39e:	cc                   	int3
   fb39f:	cc                   	int3
