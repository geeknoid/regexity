
target/structural-count-focused/.focused-artifacts/549519182a866d52ae6ebe1a3abaf5d01eb4ed9105b5e4aac7a33f3bc2e4ec98-9div4vvz/focused-f6d8b9bb0affc82d:     file format elf64-x86-64


Disassembly of section .text:

00000000000fb340 <<regexity_focused_instructions::Input>::run_regexity>:
   fb340:	55                   	push   %rbp
   fb341:	41 57                	push   %r15
   fb343:	41 56                	push   %r14
   fb345:	41 55                	push   %r13
   fb347:	41 54                	push   %r12
   fb349:	53                   	push   %rbx
   fb34a:	48 81 ec 08 02 00 00 	sub    $0x208,%rsp
   fb351:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb358:	00 00 
   fb35a:	48 89 84 24 00 02 00 	mov    %rax,0x200(%rsp)
   fb361:	00 
   fb362:	48 8b 47 38          	mov    0x38(%rdi),%rax
   fb366:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb36d:	00 
   fb36e:	48 8d 84 24 20 01 00 	lea    0x120(%rsp),%rax
   fb375:	00 
   fb376:	4c 8b ac 24 20 01 00 	mov    0x120(%rsp),%r13
   fb37d:	00 
   fb37e:	4d 85 ed             	test   %r13,%r13
   fb381:	0f 84 25 07 00 00    	je     fbaac <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb387:	48 8b 6f 08          	mov    0x8(%rdi),%rbp
   fb38b:	48 8b 47 10          	mov    0x10(%rdi),%rax
   fb38f:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
   fb394:	0f b6 47 40          	movzbl 0x40(%rdi),%eax
   fb398:	3c 03                	cmp    $0x3,%al
   fb39a:	0f 87 3c 07 00 00    	ja     fbadc <<regexity_focused_instructions::Input>::run_regexity+0x79c>
   fb3a0:	0f b6 c0             	movzbl %al,%eax
   fb3a3:	48 8d 0d 26 eb f4 ff 	lea    -0xb14da(%rip),%rcx        # 49ed0 <GCC_except_table142+0x9798>
   fb3aa:	48 63 04 81          	movslq (%rcx,%rax,4),%rax
   fb3ae:	48 01 c8             	add    %rcx,%rax
   fb3b1:	ff e0                	jmp    *%rax
   fb3b3:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fb3ba:	00 
   fb3bb:	4c 8b 35 fe 72 17 00 	mov    0x1772fe(%rip),%r14        # 2726c0 <_DYNAMIC+0x4c0>
   fb3c2:	eb 2a                	jmp    fb3ee <<regexity_focused_instructions::Input>::run_regexity+0xae>
   fb3c4:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb3cb:	00 00 00 00 00 
   fb3d0:	e8 1b da ff ff       	call   f8df0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   fb3d5:	83 bc 24 30 01 00 00 	cmpl   $0x2,0x130(%rsp)
   fb3dc:	02 
   fb3dd:	0f 95 84 24 20 01 00 	setne  0x120(%rsp)
   fb3e4:	00 
   fb3e5:	49 ff cd             	dec    %r13
   fb3e8:	0f 84 be 06 00 00    	je     fbaac <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb3ee:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb3f5:	00 
   fb3f6:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb3fb:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb402:	00 
   fb403:	48 8b b4 24 20 01 00 	mov    0x120(%rsp),%rsi
   fb40a:	00 
   fb40b:	48 8b 94 24 28 01 00 	mov    0x128(%rsp),%rdx
   fb412:	00 
   fb413:	48 89 df             	mov    %rbx,%rdi
   fb416:	31 c9                	xor    %ecx,%ecx
   fb418:	48 81 fa 01 10 00 00 	cmp    $0x1001,%rdx
   fb41f:	72 af                	jb     fb3d0 <<regexity_focused_instructions::Input>::run_regexity+0x90>
   fb421:	41 ff d6             	call   *%r14
   fb424:	eb af                	jmp    fb3d5 <<regexity_focused_instructions::Input>::run_regexity+0x95>
   fb426:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fb42d:	00 
   fb42e:	4c 8b 35 93 72 17 00 	mov    0x177293(%rip),%r14        # 2726c8 <_DYNAMIC+0x4c8>
   fb435:	4c 8d 7c 24 40       	lea    0x40(%rsp),%r15
   fb43a:	4c 8b 25 ff 6f 17 00 	mov    0x176fff(%rip),%r12        # 272440 <_DYNAMIC+0x240>
   fb441:	eb 16                	jmp    fb459 <<regexity_focused_instructions::Input>::run_regexity+0x119>
   fb443:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb44a:	84 00 00 00 00 00 
   fb450:	49 ff cd             	dec    %r13
   fb453:	0f 84 53 06 00 00    	je     fbaac <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb459:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb460:	00 
   fb461:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb466:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb46d:	00 
   fb46e:	48 8b 94 24 20 01 00 	mov    0x120(%rsp),%rdx
   fb475:	00 
   fb476:	48 8b 8c 24 28 01 00 	mov    0x128(%rsp),%rcx
   fb47d:	00 
   fb47e:	48 89 df             	mov    %rbx,%rdi
   fb481:	45 31 c0             	xor    %r8d,%r8d
   fb484:	c5 f8 77             	vzeroupper
   fb487:	41 ff d6             	call   *%r14
   fb48a:	c5 fc 10 84 24 e0 01 	vmovups 0x1e0(%rsp),%ymm0
   fb491:	00 00 
   fb493:	c5 fc 11 84 24 00 01 	vmovups %ymm0,0x100(%rsp)
   fb49a:	00 00 
   fb49c:	c5 fc 10 84 24 c0 01 	vmovups 0x1c0(%rsp),%ymm0
   fb4a3:	00 00 
   fb4a5:	c5 fc 11 84 24 e0 00 	vmovups %ymm0,0xe0(%rsp)
   fb4ac:	00 00 
   fb4ae:	c5 fc 10 84 24 a0 01 	vmovups 0x1a0(%rsp),%ymm0
   fb4b5:	00 00 
   fb4b7:	c5 fc 11 84 24 c0 00 	vmovups %ymm0,0xc0(%rsp)
   fb4be:	00 00 
   fb4c0:	c5 fe 6f 84 24 20 01 	vmovdqu 0x120(%rsp),%ymm0
   fb4c7:	00 00 
   fb4c9:	c5 fe 6f 8c 24 40 01 	vmovdqu 0x140(%rsp),%ymm1
   fb4d0:	00 00 
   fb4d2:	c5 fe 6f 94 24 60 01 	vmovdqu 0x160(%rsp),%ymm2
   fb4d9:	00 00 
   fb4db:	c5 fe 6f 9c 24 80 01 	vmovdqu 0x180(%rsp),%ymm3
   fb4e2:	00 00 
   fb4e4:	c5 fe 7f 9c 24 a0 00 	vmovdqu %ymm3,0xa0(%rsp)
   fb4eb:	00 00 
   fb4ed:	c5 fe 7f 94 24 80 00 	vmovdqu %ymm2,0x80(%rsp)
   fb4f4:	00 00 
   fb4f6:	c5 fe 7f 4c 24 60    	vmovdqu %ymm1,0x60(%rsp)
   fb4fc:	c5 fe 7f 44 24 40    	vmovdqu %ymm0,0x40(%rsp)
   fb502:	48 8b 44 24 40       	mov    0x40(%rsp),%rax
   fb507:	48 83 f8 ff          	cmp    $0xffffffffffffffff,%rax
   fb50b:	0f 84 3f ff ff ff    	je     fb450 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb511:	48 83 f8 02          	cmp    $0x2,%rax
   fb515:	0f 85 35 ff ff ff    	jne    fb450 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb51b:	48 8b 44 24 48       	mov    0x48(%rsp),%rax
   fb520:	48 85 c0             	test   %rax,%rax
   fb523:	0f 84 27 ff ff ff    	je     fb450 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb529:	48 8b 7c 24 50       	mov    0x50(%rsp),%rdi
   fb52e:	48 c1 e0 03          	shl    $0x3,%rax
   fb532:	48 8d 34 40          	lea    (%rax,%rax,2),%rsi
   fb536:	ba 08 00 00 00       	mov    $0x8,%edx
   fb53b:	c5 f8 77             	vzeroupper
   fb53e:	41 ff d4             	call   *%r12
   fb541:	e9 0a ff ff ff       	jmp    fb450 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb546:	31 f6                	xor    %esi,%esi
   fb548:	4c 8d a4 24 20 01 00 	lea    0x120(%rsp),%r12
   fb54f:	00 
   fb550:	48 8b 1d 79 71 17 00 	mov    0x177179(%rip),%rbx        # 2726d0 <_DYNAMIC+0x4d0>
   fb557:	c4 62 7d 59 0d 90 df 	vpbroadcastq -0xb2070(%rip),%ymm9        # 494f0 <GCC_except_table142+0x8db8>
   fb55e:	f4 ff 
   fb560:	48 89 2c 24          	mov    %rbp,(%rsp)
   fb564:	c5 7e 7f 4c 24 20    	vmovdqu %ymm9,0x20(%rsp)
   fb56a:	eb 25                	jmp    fb591 <<regexity_focused_instructions::Input>::run_regexity+0x251>
   fb56c:	31 c0                	xor    %eax,%eax
   fb56e:	49 89 ec             	mov    %rbp,%r12
   fb571:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb575:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb57a:	48 ff c0             	inc    %rax
   fb57d:	48 ff c6             	inc    %rsi
   fb580:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb587:	00 
   fb588:	4c 39 ee             	cmp    %r13,%rsi
   fb58b:	0f 84 1b 05 00 00    	je     fbaac <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb591:	48 89 74 24 10       	mov    %rsi,0x10(%rsp)
   fb596:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb59d:	00 
   fb59e:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb5a3:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb5aa:	00 
   fb5ab:	4c 89 e5             	mov    %r12,%rbp
   fb5ae:	4c 8b b4 24 20 01 00 	mov    0x120(%rsp),%r14
   fb5b5:	00 
   fb5b6:	4c 8b bc 24 28 01 00 	mov    0x128(%rsp),%r15
   fb5bd:	00 
   fb5be:	4f 8d 24 3e          	lea    (%r14,%r15,1),%r12
   fb5c2:	48 8b 03             	mov    (%rbx),%rax
   fb5c5:	bf 0a 00 00 00       	mov    $0xa,%edi
   fb5ca:	4c 89 f6             	mov    %r14,%rsi
   fb5cd:	4c 89 e2             	mov    %r12,%rdx
   fb5d0:	c5 f8 77             	vzeroupper
   fb5d3:	ff d0                	call   *%rax
   fb5d5:	a8 01                	test   $0x1,%al
   fb5d7:	0f 84 e3 00 00 00    	je     fb6c0 <<regexity_focused_instructions::Input>::run_regexity+0x380>
   fb5dd:	48 8b 03             	mov    (%rbx),%rax
   fb5e0:	bf 0a 00 00 00       	mov    $0xa,%edi
   fb5e5:	4c 89 f6             	mov    %r14,%rsi
   fb5e8:	4c 89 e2             	mov    %r12,%rdx
   fb5eb:	ff d0                	call   *%rax
   fb5ed:	a8 01                	test   $0x1,%al
   fb5ef:	0f 84 0b 01 00 00    	je     fb700 <<regexity_focused_instructions::Input>::run_regexity+0x3c0>
   fb5f5:	48 8b 05 dc 70 17 00 	mov    0x1770dc(%rip),%rax        # 2726d8 <_DYNAMIC+0x4d8>
   fb5fc:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb603:	00 
   fb604:	48 c7 84 24 28 01 00 	movq   $0x103b,0x128(%rsp)
   fb60b:	00 3b 10 00 00 
   fb610:	48 8b 05 c9 70 17 00 	mov    0x1770c9(%rip),%rax        # 2726e0 <_DYNAMIC+0x4e0>
   fb617:	48 89 84 24 30 01 00 	mov    %rax,0x130(%rsp)
   fb61e:	00 
   fb61f:	48 c7 84 24 38 01 00 	movq   $0x103b,0x138(%rsp)
   fb626:	00 3b 10 00 00 
   fb62b:	48 8b 05 b6 70 17 00 	mov    0x1770b6(%rip),%rax        # 2726e8 <_DYNAMIC+0x4e8>
   fb632:	48 89 84 24 40 01 00 	mov    %rax,0x140(%rsp)
   fb639:	00 
   fb63a:	48 c7 84 24 48 01 00 	movq   $0x103b,0x148(%rsp)
   fb641:	00 3b 10 00 00 
   fb646:	48 8b 05 a3 70 17 00 	mov    0x1770a3(%rip),%rax        # 2726f0 <_DYNAMIC+0x4f0>
   fb64d:	48 89 84 24 50 01 00 	mov    %rax,0x150(%rsp)
   fb654:	00 
   fb655:	48 c7 84 24 58 01 00 	movq   $0x103b,0x158(%rsp)
   fb65c:	00 3b 10 00 00 
   fb661:	48 8b 05 90 70 17 00 	mov    0x177090(%rip),%rax        # 2726f8 <_DYNAMIC+0x4f8>
   fb668:	48 89 84 24 60 01 00 	mov    %rax,0x160(%rsp)
   fb66f:	00 
   fb670:	48 c7 84 24 68 01 00 	movq   $0x144f,0x168(%rsp)
   fb677:	00 4f 14 00 00 
   fb67c:	c7 84 24 70 01 00 00 	movl   $0x103a,0x170(%rsp)
   fb683:	3a 10 00 00 
   fb687:	66 c7 84 24 74 01 00 	movw   $0x10a,0x174(%rsp)
   fb68e:	00 0a 01 
   fb691:	49 89 ec             	mov    %rbp,%r12
   fb694:	48 89 ef             	mov    %rbp,%rdi
   fb697:	4c 89 f6             	mov    %r14,%rsi
   fb69a:	4c 89 fa             	mov    %r15,%rdx
   fb69d:	31 c9                	xor    %ecx,%ecx
   fb69f:	ff 15 3b 6f 17 00    	call   *0x176f3b(%rip)        # 2725e0 <_DYNAMIC+0x3e0>
   fb6a5:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb6a9:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb6ae:	48 8b 1d 1b 70 17 00 	mov    0x17701b(%rip),%rbx        # 2726d0 <_DYNAMIC+0x4d0>
   fb6b5:	e9 c3 fe ff ff       	jmp    fb57d <<regexity_focused_instructions::Input>::run_regexity+0x23d>
   fb6ba:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   fb6c0:	4d 85 ff             	test   %r15,%r15
   fb6c3:	0f 84 a3 fe ff ff    	je     fb56c <<regexity_focused_instructions::Input>::run_regexity+0x22c>
   fb6c9:	49 83 ff 04          	cmp    $0x4,%r15
   fb6cd:	49 89 ec             	mov    %rbp,%r12
   fb6d0:	c4 62 79 58 05 87 ca 	vpbroadcastd -0xb3579(%rip),%xmm8        # 48160 <GCC_except_table142+0x7a28>
   fb6d7:	f4 ff 
   fb6d9:	c5 7e 6f 4c 24 20    	vmovdqu 0x20(%rsp),%ymm9
   fb6df:	c4 62 79 58 15 78 ca 	vpbroadcastd -0xb3588(%rip),%xmm10        # 48160 <GCC_except_table142+0x7a28>
   fb6e6:	f4 ff 
   fb6e8:	73 41                	jae    fb72b <<regexity_focused_instructions::Input>::run_regexity+0x3eb>
   fb6ea:	31 c9                	xor    %ecx,%ecx
   fb6ec:	31 c0                	xor    %eax,%eax
   fb6ee:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb6f2:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb6f7:	e9 b4 02 00 00       	jmp    fb9b0 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fb6fc:	0f 1f 40 00          	nopl   0x0(%rax)
   fb700:	49 83 ff 04          	cmp    $0x4,%r15
   fb704:	49 89 ec             	mov    %rbp,%r12
   fb707:	c4 62 79 58 05 50 ca 	vpbroadcastd -0xb35b0(%rip),%xmm8        # 48160 <GCC_except_table142+0x7a28>
   fb70e:	f4 ff 
   fb710:	73 31                	jae    fb743 <<regexity_focused_instructions::Input>::run_regexity+0x403>
   fb712:	31 c9                	xor    %ecx,%ecx
   fb714:	31 c0                	xor    %eax,%eax
   fb716:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb71a:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb71f:	48 8b 1d aa 6f 17 00 	mov    0x176faa(%rip),%rbx        # 2726d0 <_DYNAMIC+0x4d0>
   fb726:	e9 a5 02 00 00       	jmp    fb9d0 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fb72b:	49 83 ff 10          	cmp    $0x10,%r15
   fb72f:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb733:	73 40                	jae    fb775 <<regexity_focused_instructions::Input>::run_regexity+0x435>
   fb735:	31 c9                	xor    %ecx,%ecx
   fb737:	31 c0                	xor    %eax,%eax
   fb739:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb73e:	e9 00 01 00 00       	jmp    fb843 <<regexity_focused_instructions::Input>::run_regexity+0x503>
   fb743:	49 83 ff 10          	cmp    $0x10,%r15
   fb747:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb74b:	48 8b 1d 7e 6f 17 00 	mov    0x176f7e(%rip),%rbx        # 2726d0 <_DYNAMIC+0x4d0>
   fb752:	c5 7e 6f 4c 24 20    	vmovdqu 0x20(%rsp),%ymm9
   fb758:	c4 62 79 58 15 ff c9 	vpbroadcastd -0xb3601(%rip),%xmm10        # 48160 <GCC_except_table142+0x7a28>
   fb75f:	f4 ff 
   fb761:	0f 83 37 01 00 00    	jae    fb89e <<regexity_focused_instructions::Input>::run_regexity+0x55e>
   fb767:	31 c9                	xor    %ecx,%ecx
   fb769:	31 c0                	xor    %eax,%eax
   fb76b:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb770:	e9 ea 01 00 00       	jmp    fb95f <<regexity_focused_instructions::Input>::run_regexity+0x61f>
   fb775:	4c 89 f9             	mov    %r15,%rcx
   fb778:	48 83 e1 f0          	and    $0xfffffffffffffff0,%rcx
   fb77c:	c5 f9 ef c0          	vpxor  %xmm0,%xmm0,%xmm0
   fb780:	31 c0                	xor    %eax,%eax
   fb782:	c5 f1 ef c9          	vpxor  %xmm1,%xmm1,%xmm1
   fb786:	c5 e9 ef d2          	vpxor  %xmm2,%xmm2,%xmm2
   fb78a:	c5 e1 ef db          	vpxor  %xmm3,%xmm3,%xmm3
   fb78e:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb793:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb79a:	84 00 00 00 00 00 
   fb7a0:	c4 c1 79 6e 24 06    	vmovd  (%r14,%rax,1),%xmm4
   fb7a6:	c4 c1 79 6e 6c 06 04 	vmovd  0x4(%r14,%rax,1),%xmm5
   fb7ad:	c4 c1 79 6e 74 06 08 	vmovd  0x8(%r14,%rax,1),%xmm6
   fb7b4:	c4 c1 79 6e 7c 06 0c 	vmovd  0xc(%r14,%rax,1),%xmm7
   fb7bb:	c4 c1 59 64 e2       	vpcmpgtb %xmm10,%xmm4,%xmm4
   fb7c0:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb7c5:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb7c9:	c5 fd d4 c4          	vpaddq %ymm4,%ymm0,%ymm0
   fb7cd:	c4 c1 51 64 e2       	vpcmpgtb %xmm10,%xmm5,%xmm4
   fb7d2:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb7d7:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb7db:	c5 f5 d4 cc          	vpaddq %ymm4,%ymm1,%ymm1
   fb7df:	c4 c1 49 64 e2       	vpcmpgtb %xmm10,%xmm6,%xmm4
   fb7e4:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb7e9:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb7ed:	c5 ed d4 d4          	vpaddq %ymm4,%ymm2,%ymm2
   fb7f1:	c4 c1 41 64 e2       	vpcmpgtb %xmm10,%xmm7,%xmm4
   fb7f6:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb7fb:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb7ff:	c5 e5 d4 dc          	vpaddq %ymm4,%ymm3,%ymm3
   fb803:	48 83 c0 10          	add    $0x10,%rax
   fb807:	48 39 c1             	cmp    %rax,%rcx
   fb80a:	75 94                	jne    fb7a0 <<regexity_focused_instructions::Input>::run_regexity+0x460>
   fb80c:	c5 f5 d4 c0          	vpaddq %ymm0,%ymm1,%ymm0
   fb810:	c5 ed d4 c0          	vpaddq %ymm0,%ymm2,%ymm0
   fb814:	c5 e5 d4 c0          	vpaddq %ymm0,%ymm3,%ymm0
   fb818:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb81e:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb822:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb827:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb82b:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb830:	49 39 cf             	cmp    %rcx,%r15
   fb833:	0f 84 41 fd ff ff    	je     fb57a <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb839:	41 f6 c7 0c          	test   $0xc,%r15b
   fb83d:	0f 84 6d 01 00 00    	je     fb9b0 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fb843:	48 89 ca             	mov    %rcx,%rdx
   fb846:	4c 89 f9             	mov    %r15,%rcx
   fb849:	48 83 e1 fc          	and    $0xfffffffffffffffc,%rcx
   fb84d:	c4 e1 f9 6e c0       	vmovq  %rax,%xmm0
   fb852:	66 66 66 66 66 2e 0f 	data16 data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb859:	1f 84 00 00 00 00 00 
   fb860:	c4 c1 79 6e 0c 16    	vmovd  (%r14,%rdx,1),%xmm1
   fb866:	c4 c1 71 64 c8       	vpcmpgtb %xmm8,%xmm1,%xmm1
   fb86b:	c4 e2 7d 32 c9       	vpmovzxbq %xmm1,%ymm1
   fb870:	c5 b5 db c9          	vpand  %ymm1,%ymm9,%ymm1
   fb874:	c5 fd d4 c1          	vpaddq %ymm1,%ymm0,%ymm0
   fb878:	48 83 c2 04          	add    $0x4,%rdx
   fb87c:	48 39 d1             	cmp    %rdx,%rcx
   fb87f:	75 df                	jne    fb860 <<regexity_focused_instructions::Input>::run_regexity+0x520>
   fb881:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb887:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb88b:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb890:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb894:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb899:	e9 22 01 00 00       	jmp    fb9c0 <<regexity_focused_instructions::Input>::run_regexity+0x680>
   fb89e:	4c 89 f9             	mov    %r15,%rcx
   fb8a1:	48 83 e1 f0          	and    $0xfffffffffffffff0,%rcx
   fb8a5:	c5 f9 ef c0          	vpxor  %xmm0,%xmm0,%xmm0
   fb8a9:	31 c0                	xor    %eax,%eax
   fb8ab:	c5 f1 ef c9          	vpxor  %xmm1,%xmm1,%xmm1
   fb8af:	c5 e9 ef d2          	vpxor  %xmm2,%xmm2,%xmm2
   fb8b3:	c5 e1 ef db          	vpxor  %xmm3,%xmm3,%xmm3
   fb8b7:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb8bc:	0f 1f 40 00          	nopl   0x0(%rax)
   fb8c0:	c4 c1 79 6e 24 06    	vmovd  (%r14,%rax,1),%xmm4
   fb8c6:	c4 c1 79 6e 6c 06 04 	vmovd  0x4(%r14,%rax,1),%xmm5
   fb8cd:	c4 c1 79 6e 74 06 08 	vmovd  0x8(%r14,%rax,1),%xmm6
   fb8d4:	c4 c1 79 6e 7c 06 0c 	vmovd  0xc(%r14,%rax,1),%xmm7
   fb8db:	c4 c1 59 64 e2       	vpcmpgtb %xmm10,%xmm4,%xmm4
   fb8e0:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb8e5:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb8e9:	c5 fd d4 c4          	vpaddq %ymm4,%ymm0,%ymm0
   fb8ed:	c4 c1 51 64 e2       	vpcmpgtb %xmm10,%xmm5,%xmm4
   fb8f2:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb8f7:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb8fb:	c5 f5 d4 cc          	vpaddq %ymm4,%ymm1,%ymm1
   fb8ff:	c4 c1 49 64 e2       	vpcmpgtb %xmm10,%xmm6,%xmm4
   fb904:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb909:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb90d:	c5 ed d4 d4          	vpaddq %ymm4,%ymm2,%ymm2
   fb911:	c4 c1 41 64 e2       	vpcmpgtb %xmm10,%xmm7,%xmm4
   fb916:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb91b:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb91f:	c5 e5 d4 dc          	vpaddq %ymm4,%ymm3,%ymm3
   fb923:	48 83 c0 10          	add    $0x10,%rax
   fb927:	48 39 c1             	cmp    %rax,%rcx
   fb92a:	75 94                	jne    fb8c0 <<regexity_focused_instructions::Input>::run_regexity+0x580>
   fb92c:	c5 f5 d4 c0          	vpaddq %ymm0,%ymm1,%ymm0
   fb930:	c5 ed d4 c0          	vpaddq %ymm0,%ymm2,%ymm0
   fb934:	c5 e5 d4 c0          	vpaddq %ymm0,%ymm3,%ymm0
   fb938:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb93e:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb942:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb947:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb94b:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb950:	49 39 cf             	cmp    %rcx,%r15
   fb953:	0f 84 21 fc ff ff    	je     fb57a <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb959:	41 f6 c7 0c          	test   $0xc,%r15b
   fb95d:	74 71                	je     fb9d0 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fb95f:	48 89 ca             	mov    %rcx,%rdx
   fb962:	4c 89 f9             	mov    %r15,%rcx
   fb965:	48 83 e1 fc          	and    $0xfffffffffffffffc,%rcx
   fb969:	c4 e1 f9 6e c0       	vmovq  %rax,%xmm0
   fb96e:	66 90                	xchg   %ax,%ax
   fb970:	c4 c1 79 6e 0c 16    	vmovd  (%r14,%rdx,1),%xmm1
   fb976:	c4 c1 71 64 c8       	vpcmpgtb %xmm8,%xmm1,%xmm1
   fb97b:	c4 e2 7d 32 c9       	vpmovzxbq %xmm1,%ymm1
   fb980:	c5 b5 db c9          	vpand  %ymm1,%ymm9,%ymm1
   fb984:	c5 fd d4 c1          	vpaddq %ymm1,%ymm0,%ymm0
   fb988:	48 83 c2 04          	add    $0x4,%rdx
   fb98c:	48 39 d1             	cmp    %rdx,%rcx
   fb98f:	75 df                	jne    fb970 <<regexity_focused_instructions::Input>::run_regexity+0x630>
   fb991:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb997:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb99b:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb9a0:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb9a4:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb9a9:	eb 35                	jmp    fb9e0 <<regexity_focused_instructions::Input>::run_regexity+0x6a0>
   fb9ab:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   fb9b0:	31 d2                	xor    %edx,%edx
   fb9b2:	41 80 3c 0e c0       	cmpb   $0xc0,(%r14,%rcx,1)
   fb9b7:	0f 9d c2             	setge  %dl
   fb9ba:	48 01 d0             	add    %rdx,%rax
   fb9bd:	48 ff c1             	inc    %rcx
   fb9c0:	49 39 cf             	cmp    %rcx,%r15
   fb9c3:	75 eb                	jne    fb9b0 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fb9c5:	e9 b0 fb ff ff       	jmp    fb57a <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb9ca:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   fb9d0:	31 d2                	xor    %edx,%edx
   fb9d2:	41 80 3c 0e c0       	cmpb   $0xc0,(%r14,%rcx,1)
   fb9d7:	0f 9d c2             	setge  %dl
   fb9da:	48 01 d0             	add    %rdx,%rax
   fb9dd:	48 ff c1             	inc    %rcx
   fb9e0:	49 39 cf             	cmp    %rcx,%r15
   fb9e3:	75 eb                	jne    fb9d0 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fb9e5:	e9 90 fb ff ff       	jmp    fb57a <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb9ea:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fb9f1:	00 
   fb9f2:	eb 34                	jmp    fba28 <<regexity_focused_instructions::Input>::run_regexity+0x6e8>
   fb9f4:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb9fb:	00 00 00 00 00 
   fba00:	4c 89 b4 24 20 01 00 	mov    %r14,0x120(%rsp)
   fba07:	00 
   fba08:	4c 89 a4 24 28 01 00 	mov    %r12,0x128(%rsp)
   fba0f:	00 
   fba10:	c5 f9 6f 44 24 10    	vmovdqa 0x10(%rsp),%xmm0
   fba16:	c5 fa 7f 84 24 30 01 	vmovdqu %xmm0,0x130(%rsp)
   fba1d:	00 00 
   fba1f:	49 ff cd             	dec    %r13
   fba22:	0f 84 84 00 00 00    	je     fbaac <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fba28:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fba2f:	00 
   fba30:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fba35:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fba3c:	00 
   fba3d:	4c 8b b4 24 20 01 00 	mov    0x120(%rsp),%r14
   fba44:	00 
   fba45:	4c 8b bc 24 28 01 00 	mov    0x128(%rsp),%r15
   fba4c:	00 
   fba4d:	48 89 df             	mov    %rbx,%rdi
   fba50:	4c 89 f6             	mov    %r14,%rsi
   fba53:	4c 89 fa             	mov    %r15,%rdx
   fba56:	31 c9                	xor    %ecx,%ecx
   fba58:	49 81 ff 01 10 00 00 	cmp    $0x1001,%r15
   fba5f:	73 0f                	jae    fba70 <<regexity_focused_instructions::Input>::run_regexity+0x730>
   fba61:	e8 8a d3 ff ff       	call   f8df0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   fba66:	eb 0e                	jmp    fba76 <<regexity_focused_instructions::Input>::run_regexity+0x736>
   fba68:	0f 1f 84 00 00 00 00 	nopl   0x0(%rax,%rax,1)
   fba6f:	00 
   fba70:	ff 15 4a 6c 17 00    	call   *0x176c4a(%rip)        # 2726c0 <_DYNAMIC+0x4c0>
   fba76:	48 8b 84 24 30 01 00 	mov    0x130(%rsp),%rax
   fba7d:	00 
   fba7e:	48 83 f8 02          	cmp    $0x2,%rax
   fba82:	4d 0f 45 e7          	cmovne %r15,%r12
   fba86:	b9 00 00 00 00       	mov    $0x0,%ecx
   fba8b:	4c 0f 44 f1          	cmove  %rcx,%r14
   fba8f:	83 f8 02             	cmp    $0x2,%eax
   fba92:	0f 84 68 ff ff ff    	je     fba00 <<regexity_focused_instructions::Input>::run_regexity+0x6c0>
   fba98:	c5 f8 28 84 24 20 01 	vmovaps 0x120(%rsp),%xmm0
   fba9f:	00 00 
   fbaa1:	c5 f8 29 44 24 10    	vmovaps %xmm0,0x10(%rsp)
   fbaa7:	e9 54 ff ff ff       	jmp    fba00 <<regexity_focused_instructions::Input>::run_regexity+0x6c0>
   fbaac:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fbab3:	00 00 
   fbab5:	48 3b 84 24 00 02 00 	cmp    0x200(%rsp),%rax
   fbabc:	00 
   fbabd:	75 15                	jne    fbad4 <<regexity_focused_instructions::Input>::run_regexity+0x794>
   fbabf:	48 81 c4 08 02 00 00 	add    $0x208,%rsp
   fbac6:	5b                   	pop    %rbx
   fbac7:	41 5c                	pop    %r12
   fbac9:	41 5d                	pop    %r13
   fbacb:	41 5e                	pop    %r14
   fbacd:	41 5f                	pop    %r15
   fbacf:	5d                   	pop    %rbp
   fbad0:	c5 f8 77             	vzeroupper
   fbad3:	c3                   	ret
   fbad4:	c5 f8 77             	vzeroupper
   fbad7:	e8 c4 d9 14 00       	call   2494a0 <__stack_chk_fail@plt>
   fbadc:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fbae3:	00 
   fbae4:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fbae9:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fbaf0:	00 
   fbaf1:	48 8d 84 24 20 01 00 	lea    0x120(%rsp),%rax
   fbaf8:	00 
   fbaf9:	0f 0b                	ud2

Disassembly of section .init:

Disassembly of section .fini:

Disassembly of section .plt:
