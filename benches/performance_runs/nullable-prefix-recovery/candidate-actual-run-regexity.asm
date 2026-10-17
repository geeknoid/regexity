
/worker-data/workspace/github-com-geeknoid-regexity-bff16d3b0da0/target/structural-count-focused/.focused-artifacts/ba17ffbc25a886269600e627fa8d62cd8de00d284f332c32f9c1a8b9223d09a1-vqlmr_2y/focused-f6d8b9bb0affc82d:     file format elf64-x86-64


Disassembly of section .text:

00000000000fb3a0 <<regexity_focused_instructions::Input>::run_regexity>:
   fb3a0:	55                   	push   %rbp
   fb3a1:	41 57                	push   %r15
   fb3a3:	41 56                	push   %r14
   fb3a5:	41 55                	push   %r13
   fb3a7:	41 54                	push   %r12
   fb3a9:	53                   	push   %rbx
   fb3aa:	48 81 ec 08 02 00 00 	sub    $0x208,%rsp
   fb3b1:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fb3b8:	00 00 
   fb3ba:	48 89 84 24 00 02 00 	mov    %rax,0x200(%rsp)
   fb3c1:	00 
   fb3c2:	48 8b 47 38          	mov    0x38(%rdi),%rax
   fb3c6:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb3cd:	00 
   fb3ce:	48 8d 84 24 20 01 00 	lea    0x120(%rsp),%rax
   fb3d5:	00 
   fb3d6:	4c 8b ac 24 20 01 00 	mov    0x120(%rsp),%r13
   fb3dd:	00 
   fb3de:	4d 85 ed             	test   %r13,%r13
   fb3e1:	0f 84 25 07 00 00    	je     fbb0c <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb3e7:	48 8b 6f 08          	mov    0x8(%rdi),%rbp
   fb3eb:	48 8b 47 10          	mov    0x10(%rdi),%rax
   fb3ef:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
   fb3f4:	0f b6 47 40          	movzbl 0x40(%rdi),%eax
   fb3f8:	3c 03                	cmp    $0x3,%al
   fb3fa:	0f 87 3c 07 00 00    	ja     fbb3c <<regexity_focused_instructions::Input>::run_regexity+0x79c>
   fb400:	0f b6 c0             	movzbl %al,%eax
   fb403:	48 8d 0d c6 ea f4 ff 	lea    -0xb153a(%rip),%rcx        # 49ed0 <GCC_except_table142+0x9798>
   fb40a:	48 63 04 81          	movslq (%rcx,%rax,4),%rax
   fb40e:	48 01 c8             	add    %rcx,%rax
   fb411:	ff e0                	jmp    *%rax
   fb413:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fb41a:	00 
   fb41b:	4c 8b 35 fe 72 17 00 	mov    0x1772fe(%rip),%r14        # 272720 <_DYNAMIC+0x4c0>
   fb422:	eb 2a                	jmp    fb44e <<regexity_focused_instructions::Input>::run_regexity+0xae>
   fb424:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb42b:	00 00 00 00 00 
   fb430:	e8 bb d9 ff ff       	call   f8df0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   fb435:	83 bc 24 30 01 00 00 	cmpl   $0x2,0x130(%rsp)
   fb43c:	02 
   fb43d:	0f 95 84 24 20 01 00 	setne  0x120(%rsp)
   fb444:	00 
   fb445:	49 ff cd             	dec    %r13
   fb448:	0f 84 be 06 00 00    	je     fbb0c <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb44e:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb455:	00 
   fb456:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb45b:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb462:	00 
   fb463:	48 8b b4 24 20 01 00 	mov    0x120(%rsp),%rsi
   fb46a:	00 
   fb46b:	48 8b 94 24 28 01 00 	mov    0x128(%rsp),%rdx
   fb472:	00 
   fb473:	48 89 df             	mov    %rbx,%rdi
   fb476:	31 c9                	xor    %ecx,%ecx
   fb478:	48 81 fa 01 10 00 00 	cmp    $0x1001,%rdx
   fb47f:	72 af                	jb     fb430 <<regexity_focused_instructions::Input>::run_regexity+0x90>
   fb481:	41 ff d6             	call   *%r14
   fb484:	eb af                	jmp    fb435 <<regexity_focused_instructions::Input>::run_regexity+0x95>
   fb486:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fb48d:	00 
   fb48e:	4c 8b 35 93 72 17 00 	mov    0x177293(%rip),%r14        # 272728 <_DYNAMIC+0x4c8>
   fb495:	4c 8d 7c 24 40       	lea    0x40(%rsp),%r15
   fb49a:	4c 8b 25 ff 6f 17 00 	mov    0x176fff(%rip),%r12        # 2724a0 <_DYNAMIC+0x240>
   fb4a1:	eb 16                	jmp    fb4b9 <<regexity_focused_instructions::Input>::run_regexity+0x119>
   fb4a3:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb4aa:	84 00 00 00 00 00 
   fb4b0:	49 ff cd             	dec    %r13
   fb4b3:	0f 84 53 06 00 00    	je     fbb0c <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb4b9:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb4c0:	00 
   fb4c1:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb4c6:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb4cd:	00 
   fb4ce:	48 8b 94 24 20 01 00 	mov    0x120(%rsp),%rdx
   fb4d5:	00 
   fb4d6:	48 8b 8c 24 28 01 00 	mov    0x128(%rsp),%rcx
   fb4dd:	00 
   fb4de:	48 89 df             	mov    %rbx,%rdi
   fb4e1:	45 31 c0             	xor    %r8d,%r8d
   fb4e4:	c5 f8 77             	vzeroupper
   fb4e7:	41 ff d6             	call   *%r14
   fb4ea:	c5 fc 10 84 24 e0 01 	vmovups 0x1e0(%rsp),%ymm0
   fb4f1:	00 00 
   fb4f3:	c5 fc 11 84 24 00 01 	vmovups %ymm0,0x100(%rsp)
   fb4fa:	00 00 
   fb4fc:	c5 fc 10 84 24 c0 01 	vmovups 0x1c0(%rsp),%ymm0
   fb503:	00 00 
   fb505:	c5 fc 11 84 24 e0 00 	vmovups %ymm0,0xe0(%rsp)
   fb50c:	00 00 
   fb50e:	c5 fc 10 84 24 a0 01 	vmovups 0x1a0(%rsp),%ymm0
   fb515:	00 00 
   fb517:	c5 fc 11 84 24 c0 00 	vmovups %ymm0,0xc0(%rsp)
   fb51e:	00 00 
   fb520:	c5 fe 6f 84 24 20 01 	vmovdqu 0x120(%rsp),%ymm0
   fb527:	00 00 
   fb529:	c5 fe 6f 8c 24 40 01 	vmovdqu 0x140(%rsp),%ymm1
   fb530:	00 00 
   fb532:	c5 fe 6f 94 24 60 01 	vmovdqu 0x160(%rsp),%ymm2
   fb539:	00 00 
   fb53b:	c5 fe 6f 9c 24 80 01 	vmovdqu 0x180(%rsp),%ymm3
   fb542:	00 00 
   fb544:	c5 fe 7f 9c 24 a0 00 	vmovdqu %ymm3,0xa0(%rsp)
   fb54b:	00 00 
   fb54d:	c5 fe 7f 94 24 80 00 	vmovdqu %ymm2,0x80(%rsp)
   fb554:	00 00 
   fb556:	c5 fe 7f 4c 24 60    	vmovdqu %ymm1,0x60(%rsp)
   fb55c:	c5 fe 7f 44 24 40    	vmovdqu %ymm0,0x40(%rsp)
   fb562:	48 8b 44 24 40       	mov    0x40(%rsp),%rax
   fb567:	48 83 f8 ff          	cmp    $0xffffffffffffffff,%rax
   fb56b:	0f 84 3f ff ff ff    	je     fb4b0 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb571:	48 83 f8 02          	cmp    $0x2,%rax
   fb575:	0f 85 35 ff ff ff    	jne    fb4b0 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb57b:	48 8b 44 24 48       	mov    0x48(%rsp),%rax
   fb580:	48 85 c0             	test   %rax,%rax
   fb583:	0f 84 27 ff ff ff    	je     fb4b0 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb589:	48 8b 7c 24 50       	mov    0x50(%rsp),%rdi
   fb58e:	48 c1 e0 03          	shl    $0x3,%rax
   fb592:	48 8d 34 40          	lea    (%rax,%rax,2),%rsi
   fb596:	ba 08 00 00 00       	mov    $0x8,%edx
   fb59b:	c5 f8 77             	vzeroupper
   fb59e:	41 ff d4             	call   *%r12
   fb5a1:	e9 0a ff ff ff       	jmp    fb4b0 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   fb5a6:	31 f6                	xor    %esi,%esi
   fb5a8:	4c 8d a4 24 20 01 00 	lea    0x120(%rsp),%r12
   fb5af:	00 
   fb5b0:	48 8b 1d 79 71 17 00 	mov    0x177179(%rip),%rbx        # 272730 <_DYNAMIC+0x4d0>
   fb5b7:	c4 62 7d 59 0d 30 df 	vpbroadcastq -0xb20d0(%rip),%ymm9        # 494f0 <GCC_except_table142+0x8db8>
   fb5be:	f4 ff 
   fb5c0:	48 89 2c 24          	mov    %rbp,(%rsp)
   fb5c4:	c5 7e 7f 4c 24 20    	vmovdqu %ymm9,0x20(%rsp)
   fb5ca:	eb 25                	jmp    fb5f1 <<regexity_focused_instructions::Input>::run_regexity+0x251>
   fb5cc:	31 c0                	xor    %eax,%eax
   fb5ce:	49 89 ec             	mov    %rbp,%r12
   fb5d1:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb5d5:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb5da:	48 ff c0             	inc    %rax
   fb5dd:	48 ff c6             	inc    %rsi
   fb5e0:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb5e7:	00 
   fb5e8:	4c 39 ee             	cmp    %r13,%rsi
   fb5eb:	0f 84 1b 05 00 00    	je     fbb0c <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fb5f1:	48 89 74 24 10       	mov    %rsi,0x10(%rsp)
   fb5f6:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fb5fd:	00 
   fb5fe:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fb603:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fb60a:	00 
   fb60b:	4c 89 e5             	mov    %r12,%rbp
   fb60e:	4c 8b b4 24 20 01 00 	mov    0x120(%rsp),%r14
   fb615:	00 
   fb616:	4c 8b bc 24 28 01 00 	mov    0x128(%rsp),%r15
   fb61d:	00 
   fb61e:	4f 8d 24 3e          	lea    (%r14,%r15,1),%r12
   fb622:	48 8b 03             	mov    (%rbx),%rax
   fb625:	bf 0a 00 00 00       	mov    $0xa,%edi
   fb62a:	4c 89 f6             	mov    %r14,%rsi
   fb62d:	4c 89 e2             	mov    %r12,%rdx
   fb630:	c5 f8 77             	vzeroupper
   fb633:	ff d0                	call   *%rax
   fb635:	a8 01                	test   $0x1,%al
   fb637:	0f 84 e3 00 00 00    	je     fb720 <<regexity_focused_instructions::Input>::run_regexity+0x380>
   fb63d:	48 8b 03             	mov    (%rbx),%rax
   fb640:	bf 0a 00 00 00       	mov    $0xa,%edi
   fb645:	4c 89 f6             	mov    %r14,%rsi
   fb648:	4c 89 e2             	mov    %r12,%rdx
   fb64b:	ff d0                	call   *%rax
   fb64d:	a8 01                	test   $0x1,%al
   fb64f:	0f 84 0b 01 00 00    	je     fb760 <<regexity_focused_instructions::Input>::run_regexity+0x3c0>
   fb655:	48 8b 05 dc 70 17 00 	mov    0x1770dc(%rip),%rax        # 272738 <_DYNAMIC+0x4d8>
   fb65c:	48 89 84 24 20 01 00 	mov    %rax,0x120(%rsp)
   fb663:	00 
   fb664:	48 c7 84 24 28 01 00 	movq   $0x103b,0x128(%rsp)
   fb66b:	00 3b 10 00 00 
   fb670:	48 8b 05 c9 70 17 00 	mov    0x1770c9(%rip),%rax        # 272740 <_DYNAMIC+0x4e0>
   fb677:	48 89 84 24 30 01 00 	mov    %rax,0x130(%rsp)
   fb67e:	00 
   fb67f:	48 c7 84 24 38 01 00 	movq   $0x103b,0x138(%rsp)
   fb686:	00 3b 10 00 00 
   fb68b:	48 8b 05 b6 70 17 00 	mov    0x1770b6(%rip),%rax        # 272748 <_DYNAMIC+0x4e8>
   fb692:	48 89 84 24 40 01 00 	mov    %rax,0x140(%rsp)
   fb699:	00 
   fb69a:	48 c7 84 24 48 01 00 	movq   $0x103b,0x148(%rsp)
   fb6a1:	00 3b 10 00 00 
   fb6a6:	48 8b 05 a3 70 17 00 	mov    0x1770a3(%rip),%rax        # 272750 <_DYNAMIC+0x4f0>
   fb6ad:	48 89 84 24 50 01 00 	mov    %rax,0x150(%rsp)
   fb6b4:	00 
   fb6b5:	48 c7 84 24 58 01 00 	movq   $0x103b,0x158(%rsp)
   fb6bc:	00 3b 10 00 00 
   fb6c1:	48 8b 05 90 70 17 00 	mov    0x177090(%rip),%rax        # 272758 <_DYNAMIC+0x4f8>
   fb6c8:	48 89 84 24 60 01 00 	mov    %rax,0x160(%rsp)
   fb6cf:	00 
   fb6d0:	48 c7 84 24 68 01 00 	movq   $0x144f,0x168(%rsp)
   fb6d7:	00 4f 14 00 00 
   fb6dc:	c7 84 24 70 01 00 00 	movl   $0x103a,0x170(%rsp)
   fb6e3:	3a 10 00 00 
   fb6e7:	66 c7 84 24 74 01 00 	movw   $0x10a,0x174(%rsp)
   fb6ee:	00 0a 01 
   fb6f1:	49 89 ec             	mov    %rbp,%r12
   fb6f4:	48 89 ef             	mov    %rbp,%rdi
   fb6f7:	4c 89 f6             	mov    %r14,%rsi
   fb6fa:	4c 89 fa             	mov    %r15,%rdx
   fb6fd:	31 c9                	xor    %ecx,%ecx
   fb6ff:	ff 15 3b 6f 17 00    	call   *0x176f3b(%rip)        # 272640 <_DYNAMIC+0x3e0>
   fb705:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb709:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb70e:	48 8b 1d 1b 70 17 00 	mov    0x17701b(%rip),%rbx        # 272730 <_DYNAMIC+0x4d0>
   fb715:	e9 c3 fe ff ff       	jmp    fb5dd <<regexity_focused_instructions::Input>::run_regexity+0x23d>
   fb71a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   fb720:	4d 85 ff             	test   %r15,%r15
   fb723:	0f 84 a3 fe ff ff    	je     fb5cc <<regexity_focused_instructions::Input>::run_regexity+0x22c>
   fb729:	49 83 ff 04          	cmp    $0x4,%r15
   fb72d:	49 89 ec             	mov    %rbp,%r12
   fb730:	c4 62 79 58 05 27 ca 	vpbroadcastd -0xb35d9(%rip),%xmm8        # 48160 <GCC_except_table142+0x7a28>
   fb737:	f4 ff 
   fb739:	c5 7e 6f 4c 24 20    	vmovdqu 0x20(%rsp),%ymm9
   fb73f:	c4 62 79 58 15 18 ca 	vpbroadcastd -0xb35e8(%rip),%xmm10        # 48160 <GCC_except_table142+0x7a28>
   fb746:	f4 ff 
   fb748:	73 41                	jae    fb78b <<regexity_focused_instructions::Input>::run_regexity+0x3eb>
   fb74a:	31 c9                	xor    %ecx,%ecx
   fb74c:	31 c0                	xor    %eax,%eax
   fb74e:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb752:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb757:	e9 b4 02 00 00       	jmp    fba10 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fb75c:	0f 1f 40 00          	nopl   0x0(%rax)
   fb760:	49 83 ff 04          	cmp    $0x4,%r15
   fb764:	49 89 ec             	mov    %rbp,%r12
   fb767:	c4 62 79 58 05 f0 c9 	vpbroadcastd -0xb3610(%rip),%xmm8        # 48160 <GCC_except_table142+0x7a28>
   fb76e:	f4 ff 
   fb770:	73 31                	jae    fb7a3 <<regexity_focused_instructions::Input>::run_regexity+0x403>
   fb772:	31 c9                	xor    %ecx,%ecx
   fb774:	31 c0                	xor    %eax,%eax
   fb776:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb77a:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb77f:	48 8b 1d aa 6f 17 00 	mov    0x176faa(%rip),%rbx        # 272730 <_DYNAMIC+0x4d0>
   fb786:	e9 a5 02 00 00       	jmp    fba30 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fb78b:	49 83 ff 10          	cmp    $0x10,%r15
   fb78f:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb793:	73 40                	jae    fb7d5 <<regexity_focused_instructions::Input>::run_regexity+0x435>
   fb795:	31 c9                	xor    %ecx,%ecx
   fb797:	31 c0                	xor    %eax,%eax
   fb799:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb79e:	e9 00 01 00 00       	jmp    fb8a3 <<regexity_focused_instructions::Input>::run_regexity+0x503>
   fb7a3:	49 83 ff 10          	cmp    $0x10,%r15
   fb7a7:	48 8b 2c 24          	mov    (%rsp),%rbp
   fb7ab:	48 8b 1d 7e 6f 17 00 	mov    0x176f7e(%rip),%rbx        # 272730 <_DYNAMIC+0x4d0>
   fb7b2:	c5 7e 6f 4c 24 20    	vmovdqu 0x20(%rsp),%ymm9
   fb7b8:	c4 62 79 58 15 9f c9 	vpbroadcastd -0xb3661(%rip),%xmm10        # 48160 <GCC_except_table142+0x7a28>
   fb7bf:	f4 ff 
   fb7c1:	0f 83 37 01 00 00    	jae    fb8fe <<regexity_focused_instructions::Input>::run_regexity+0x55e>
   fb7c7:	31 c9                	xor    %ecx,%ecx
   fb7c9:	31 c0                	xor    %eax,%eax
   fb7cb:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb7d0:	e9 ea 01 00 00       	jmp    fb9bf <<regexity_focused_instructions::Input>::run_regexity+0x61f>
   fb7d5:	4c 89 f9             	mov    %r15,%rcx
   fb7d8:	48 83 e1 f0          	and    $0xfffffffffffffff0,%rcx
   fb7dc:	c5 f9 ef c0          	vpxor  %xmm0,%xmm0,%xmm0
   fb7e0:	31 c0                	xor    %eax,%eax
   fb7e2:	c5 f1 ef c9          	vpxor  %xmm1,%xmm1,%xmm1
   fb7e6:	c5 e9 ef d2          	vpxor  %xmm2,%xmm2,%xmm2
   fb7ea:	c5 e1 ef db          	vpxor  %xmm3,%xmm3,%xmm3
   fb7ee:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb7f3:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb7fa:	84 00 00 00 00 00 
   fb800:	c4 c1 79 6e 24 06    	vmovd  (%r14,%rax,1),%xmm4
   fb806:	c4 c1 79 6e 6c 06 04 	vmovd  0x4(%r14,%rax,1),%xmm5
   fb80d:	c4 c1 79 6e 74 06 08 	vmovd  0x8(%r14,%rax,1),%xmm6
   fb814:	c4 c1 79 6e 7c 06 0c 	vmovd  0xc(%r14,%rax,1),%xmm7
   fb81b:	c4 c1 59 64 e2       	vpcmpgtb %xmm10,%xmm4,%xmm4
   fb820:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb825:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb829:	c5 fd d4 c4          	vpaddq %ymm4,%ymm0,%ymm0
   fb82d:	c4 c1 51 64 e2       	vpcmpgtb %xmm10,%xmm5,%xmm4
   fb832:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb837:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb83b:	c5 f5 d4 cc          	vpaddq %ymm4,%ymm1,%ymm1
   fb83f:	c4 c1 49 64 e2       	vpcmpgtb %xmm10,%xmm6,%xmm4
   fb844:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb849:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb84d:	c5 ed d4 d4          	vpaddq %ymm4,%ymm2,%ymm2
   fb851:	c4 c1 41 64 e2       	vpcmpgtb %xmm10,%xmm7,%xmm4
   fb856:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb85b:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb85f:	c5 e5 d4 dc          	vpaddq %ymm4,%ymm3,%ymm3
   fb863:	48 83 c0 10          	add    $0x10,%rax
   fb867:	48 39 c1             	cmp    %rax,%rcx
   fb86a:	75 94                	jne    fb800 <<regexity_focused_instructions::Input>::run_regexity+0x460>
   fb86c:	c5 f5 d4 c0          	vpaddq %ymm0,%ymm1,%ymm0
   fb870:	c5 ed d4 c0          	vpaddq %ymm0,%ymm2,%ymm0
   fb874:	c5 e5 d4 c0          	vpaddq %ymm0,%ymm3,%ymm0
   fb878:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb87e:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb882:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb887:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb88b:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb890:	49 39 cf             	cmp    %rcx,%r15
   fb893:	0f 84 41 fd ff ff    	je     fb5da <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb899:	41 f6 c7 0c          	test   $0xc,%r15b
   fb89d:	0f 84 6d 01 00 00    	je     fba10 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fb8a3:	48 89 ca             	mov    %rcx,%rdx
   fb8a6:	4c 89 f9             	mov    %r15,%rcx
   fb8a9:	48 83 e1 fc          	and    $0xfffffffffffffffc,%rcx
   fb8ad:	c4 e1 f9 6e c0       	vmovq  %rax,%xmm0
   fb8b2:	66 66 66 66 66 2e 0f 	data16 data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   fb8b9:	1f 84 00 00 00 00 00 
   fb8c0:	c4 c1 79 6e 0c 16    	vmovd  (%r14,%rdx,1),%xmm1
   fb8c6:	c4 c1 71 64 c8       	vpcmpgtb %xmm8,%xmm1,%xmm1
   fb8cb:	c4 e2 7d 32 c9       	vpmovzxbq %xmm1,%ymm1
   fb8d0:	c5 b5 db c9          	vpand  %ymm1,%ymm9,%ymm1
   fb8d4:	c5 fd d4 c1          	vpaddq %ymm1,%ymm0,%ymm0
   fb8d8:	48 83 c2 04          	add    $0x4,%rdx
   fb8dc:	48 39 d1             	cmp    %rdx,%rcx
   fb8df:	75 df                	jne    fb8c0 <<regexity_focused_instructions::Input>::run_regexity+0x520>
   fb8e1:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb8e7:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb8eb:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb8f0:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb8f4:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb8f9:	e9 22 01 00 00       	jmp    fba20 <<regexity_focused_instructions::Input>::run_regexity+0x680>
   fb8fe:	4c 89 f9             	mov    %r15,%rcx
   fb901:	48 83 e1 f0          	and    $0xfffffffffffffff0,%rcx
   fb905:	c5 f9 ef c0          	vpxor  %xmm0,%xmm0,%xmm0
   fb909:	31 c0                	xor    %eax,%eax
   fb90b:	c5 f1 ef c9          	vpxor  %xmm1,%xmm1,%xmm1
   fb90f:	c5 e9 ef d2          	vpxor  %xmm2,%xmm2,%xmm2
   fb913:	c5 e1 ef db          	vpxor  %xmm3,%xmm3,%xmm3
   fb917:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   fb91c:	0f 1f 40 00          	nopl   0x0(%rax)
   fb920:	c4 c1 79 6e 24 06    	vmovd  (%r14,%rax,1),%xmm4
   fb926:	c4 c1 79 6e 6c 06 04 	vmovd  0x4(%r14,%rax,1),%xmm5
   fb92d:	c4 c1 79 6e 74 06 08 	vmovd  0x8(%r14,%rax,1),%xmm6
   fb934:	c4 c1 79 6e 7c 06 0c 	vmovd  0xc(%r14,%rax,1),%xmm7
   fb93b:	c4 c1 59 64 e2       	vpcmpgtb %xmm10,%xmm4,%xmm4
   fb940:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb945:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb949:	c5 fd d4 c4          	vpaddq %ymm4,%ymm0,%ymm0
   fb94d:	c4 c1 51 64 e2       	vpcmpgtb %xmm10,%xmm5,%xmm4
   fb952:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb957:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb95b:	c5 f5 d4 cc          	vpaddq %ymm4,%ymm1,%ymm1
   fb95f:	c4 c1 49 64 e2       	vpcmpgtb %xmm10,%xmm6,%xmm4
   fb964:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb969:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb96d:	c5 ed d4 d4          	vpaddq %ymm4,%ymm2,%ymm2
   fb971:	c4 c1 41 64 e2       	vpcmpgtb %xmm10,%xmm7,%xmm4
   fb976:	c4 e2 7d 32 e4       	vpmovzxbq %xmm4,%ymm4
   fb97b:	c5 b5 db e4          	vpand  %ymm4,%ymm9,%ymm4
   fb97f:	c5 e5 d4 dc          	vpaddq %ymm4,%ymm3,%ymm3
   fb983:	48 83 c0 10          	add    $0x10,%rax
   fb987:	48 39 c1             	cmp    %rax,%rcx
   fb98a:	75 94                	jne    fb920 <<regexity_focused_instructions::Input>::run_regexity+0x580>
   fb98c:	c5 f5 d4 c0          	vpaddq %ymm0,%ymm1,%ymm0
   fb990:	c5 ed d4 c0          	vpaddq %ymm0,%ymm2,%ymm0
   fb994:	c5 e5 d4 c0          	vpaddq %ymm0,%ymm3,%ymm0
   fb998:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb99e:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb9a2:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fb9a7:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb9ab:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fb9b0:	49 39 cf             	cmp    %rcx,%r15
   fb9b3:	0f 84 21 fc ff ff    	je     fb5da <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fb9b9:	41 f6 c7 0c          	test   $0xc,%r15b
   fb9bd:	74 71                	je     fba30 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fb9bf:	48 89 ca             	mov    %rcx,%rdx
   fb9c2:	4c 89 f9             	mov    %r15,%rcx
   fb9c5:	48 83 e1 fc          	and    $0xfffffffffffffffc,%rcx
   fb9c9:	c4 e1 f9 6e c0       	vmovq  %rax,%xmm0
   fb9ce:	66 90                	xchg   %ax,%ax
   fb9d0:	c4 c1 79 6e 0c 16    	vmovd  (%r14,%rdx,1),%xmm1
   fb9d6:	c4 c1 71 64 c8       	vpcmpgtb %xmm8,%xmm1,%xmm1
   fb9db:	c4 e2 7d 32 c9       	vpmovzxbq %xmm1,%ymm1
   fb9e0:	c5 b5 db c9          	vpand  %ymm1,%ymm9,%ymm1
   fb9e4:	c5 fd d4 c1          	vpaddq %ymm1,%ymm0,%ymm0
   fb9e8:	48 83 c2 04          	add    $0x4,%rdx
   fb9ec:	48 39 d1             	cmp    %rdx,%rcx
   fb9ef:	75 df                	jne    fb9d0 <<regexity_focused_instructions::Input>::run_regexity+0x630>
   fb9f1:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   fb9f7:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fb9fb:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   fba00:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   fba04:	c4 e1 f9 7e c0       	vmovq  %xmm0,%rax
   fba09:	eb 35                	jmp    fba40 <<regexity_focused_instructions::Input>::run_regexity+0x6a0>
   fba0b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   fba10:	31 d2                	xor    %edx,%edx
   fba12:	41 80 3c 0e c0       	cmpb   $0xc0,(%r14,%rcx,1)
   fba17:	0f 9d c2             	setge  %dl
   fba1a:	48 01 d0             	add    %rdx,%rax
   fba1d:	48 ff c1             	inc    %rcx
   fba20:	49 39 cf             	cmp    %rcx,%r15
   fba23:	75 eb                	jne    fba10 <<regexity_focused_instructions::Input>::run_regexity+0x670>
   fba25:	e9 b0 fb ff ff       	jmp    fb5da <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fba2a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   fba30:	31 d2                	xor    %edx,%edx
   fba32:	41 80 3c 0e c0       	cmpb   $0xc0,(%r14,%rcx,1)
   fba37:	0f 9d c2             	setge  %dl
   fba3a:	48 01 d0             	add    %rdx,%rax
   fba3d:	48 ff c1             	inc    %rcx
   fba40:	49 39 cf             	cmp    %rcx,%r15
   fba43:	75 eb                	jne    fba30 <<regexity_focused_instructions::Input>::run_regexity+0x690>
   fba45:	e9 90 fb ff ff       	jmp    fb5da <<regexity_focused_instructions::Input>::run_regexity+0x23a>
   fba4a:	48 8d 9c 24 20 01 00 	lea    0x120(%rsp),%rbx
   fba51:	00 
   fba52:	eb 34                	jmp    fba88 <<regexity_focused_instructions::Input>::run_regexity+0x6e8>
   fba54:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   fba5b:	00 00 00 00 00 
   fba60:	4c 89 b4 24 20 01 00 	mov    %r14,0x120(%rsp)
   fba67:	00 
   fba68:	4c 89 a4 24 28 01 00 	mov    %r12,0x128(%rsp)
   fba6f:	00 
   fba70:	c5 f9 6f 44 24 10    	vmovdqa 0x10(%rsp),%xmm0
   fba76:	c5 fa 7f 84 24 30 01 	vmovdqu %xmm0,0x130(%rsp)
   fba7d:	00 00 
   fba7f:	49 ff cd             	dec    %r13
   fba82:	0f 84 84 00 00 00    	je     fbb0c <<regexity_focused_instructions::Input>::run_regexity+0x76c>
   fba88:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fba8f:	00 
   fba90:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fba95:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fba9c:	00 
   fba9d:	4c 8b b4 24 20 01 00 	mov    0x120(%rsp),%r14
   fbaa4:	00 
   fbaa5:	4c 8b bc 24 28 01 00 	mov    0x128(%rsp),%r15
   fbaac:	00 
   fbaad:	48 89 df             	mov    %rbx,%rdi
   fbab0:	4c 89 f6             	mov    %r14,%rsi
   fbab3:	4c 89 fa             	mov    %r15,%rdx
   fbab6:	31 c9                	xor    %ecx,%ecx
   fbab8:	49 81 ff 01 10 00 00 	cmp    $0x1001,%r15
   fbabf:	73 0f                	jae    fbad0 <<regexity_focused_instructions::Input>::run_regexity+0x730>
   fbac1:	e8 2a d3 ff ff       	call   f8df0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   fbac6:	eb 0e                	jmp    fbad6 <<regexity_focused_instructions::Input>::run_regexity+0x736>
   fbac8:	0f 1f 84 00 00 00 00 	nopl   0x0(%rax,%rax,1)
   fbacf:	00 
   fbad0:	ff 15 4a 6c 17 00    	call   *0x176c4a(%rip)        # 272720 <_DYNAMIC+0x4c0>
   fbad6:	48 8b 84 24 30 01 00 	mov    0x130(%rsp),%rax
   fbadd:	00 
   fbade:	48 83 f8 02          	cmp    $0x2,%rax
   fbae2:	4d 0f 45 e7          	cmovne %r15,%r12
   fbae6:	b9 00 00 00 00       	mov    $0x0,%ecx
   fbaeb:	4c 0f 44 f1          	cmove  %rcx,%r14
   fbaef:	83 f8 02             	cmp    $0x2,%eax
   fbaf2:	0f 84 68 ff ff ff    	je     fba60 <<regexity_focused_instructions::Input>::run_regexity+0x6c0>
   fbaf8:	c5 f8 28 84 24 20 01 	vmovaps 0x120(%rsp),%xmm0
   fbaff:	00 00 
   fbb01:	c5 f8 29 44 24 10    	vmovaps %xmm0,0x10(%rsp)
   fbb07:	e9 54 ff ff ff       	jmp    fba60 <<regexity_focused_instructions::Input>::run_regexity+0x6c0>
   fbb0c:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   fbb13:	00 00 
   fbb15:	48 3b 84 24 00 02 00 	cmp    0x200(%rsp),%rax
   fbb1c:	00 
   fbb1d:	75 15                	jne    fbb34 <<regexity_focused_instructions::Input>::run_regexity+0x794>
   fbb1f:	48 81 c4 08 02 00 00 	add    $0x208,%rsp
   fbb26:	5b                   	pop    %rbx
   fbb27:	41 5c                	pop    %r12
   fbb29:	41 5d                	pop    %r13
   fbb2b:	41 5e                	pop    %r14
   fbb2d:	41 5f                	pop    %r15
   fbb2f:	5d                   	pop    %rbp
   fbb30:	c5 f8 77             	vzeroupper
   fbb33:	c3                   	ret
   fbb34:	c5 f8 77             	vzeroupper
   fbb37:	e8 c4 d9 14 00       	call   249500 <__stack_chk_fail@plt>
   fbb3c:	48 89 ac 24 20 01 00 	mov    %rbp,0x120(%rsp)
   fbb43:	00 
   fbb44:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fbb49:	48 89 84 24 28 01 00 	mov    %rax,0x128(%rsp)
   fbb50:	00 
   fbb51:	48 8d 84 24 20 01 00 	lea    0x120(%rsp),%rax
   fbb58:	00 
   fbb59:	0f 0b                	ud2

Disassembly of section .init:

Disassembly of section .fini:

Disassembly of section .plt:
