
undefined4 FUN_6f69d0c0(void)

{
  ushort uVar1;
  int *piVar2;
  bool bVar3;
  bool bVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int in_ECX;
  int *in_EDX;
  int local_20;
  int local_c;
  
  iVar10 = *in_EDX;
  iVar5 = FUN_6f651540(*(undefined1 *)(iVar10 + 0x15));
  uVar1 = *(ushort *)(iVar10 + 0x18);
  iVar6 = FUN_6f69b580(uVar1 >> 5 & 1,uVar1 >> 1 & 1,uVar1 >> 6 & 1,in_EDX[0xc],in_EDX[0xd]);
  iVar9 = in_EDX[0xb];
  piVar2 = (int *)in_EDX[3];
  local_20 = 3;
  if (iVar5 == 0) {
LAB_6f69d1d2:
    if (in_EDX[5] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
    if (in_EDX[6] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
    if (in_EDX[4] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
    if (in_EDX[9] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
    if (in_EDX[8] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
    if (in_EDX[7] != 0) {
      FUN_6f773490(in_ECX + 0x164);
    }
  }
  else {
    iVar5 = FUN_6f680830(*(undefined4 *)(iVar10 + 0x1c),*(undefined1 *)(iVar10 + 0x15),iVar9,piVar2)
    ;
    if (piVar2 == (int *)0x0) {
LAB_6f69d16d:
      bVar3 = false;
    }
    else {
      iVar7 = (**(code **)(*piVar2 + 0x1c))();
      iVar8 = FUN_6f63a8d0();
      if (iVar7 != iVar8) goto LAB_6f69d16d;
      bVar3 = true;
    }
    if ((piVar2 == (int *)0x0) || ((*(byte *)(piVar2 + 8) & 1) == 0)) {
      bVar4 = false;
    }
    else {
      bVar4 = true;
    }
    if (iVar5 != 0) {
      if ((iVar5 != 1) && ((!bVar3 || (!bVar4)))) {
        local_20 = 2;
        iVar5 = FUN_6f680620(*(undefined4 *)(iVar10 + 0x1c),*(undefined1 *)(iVar10 + 0x15),iVar9,
                             in_EDX + 1,in_EDX + 2);
      }
      if (iVar5 != 0) goto LAB_6f69d1d2;
    }
    if ((((*(uint *)(in_ECX + 0x5c) & 0x20000000) == 0) || (0 < *(int *)(in_ECX + 0x200))) ||
       (in_EDX[10] == 0)) {
      if (*(int *)(in_ECX + 0x1fc) == 0x10) {
        local_c = in_EDX[5];
        iVar9 = in_EDX[8];
      }
      else {
        local_c = in_EDX[4];
        iVar9 = in_EDX[7];
      }
    }
    else {
      local_c = in_EDX[6];
      iVar9 = in_EDX[9];
    }
    if ((*(uint *)(iVar10 + 0x1c) < 0xd003b) || (bVar3 = true, 0xd0046 < *(uint *)(iVar10 + 0x1c)))
    {
      bVar3 = false;
    }
    iVar5 = in_EDX[0xe];
    in_EDX[0xe] = iVar5 + 1;
    in_EDX[iVar5 * 9 + 0xf] = in_ECX;
    in_EDX[iVar5 * 9 + 0x16] = local_c;
    in_EDX[iVar5 * 9 + 0x17] = iVar9;
    iVar9 = FUN_6f66a330(*(undefined4 *)(iVar10 + 0x1c));
    in_EDX[iVar5 * 9 + 0x10] = iVar9;
    iVar9 = FUN_6f66a330(0);
    in_EDX[iVar5 * 9 + 0x11] = iVar9;
    if (bVar3) {
      iVar10 = FUN_6f66a390(*(undefined4 *)(iVar10 + 0x1c));
    }
    else if (piVar2 == (int *)0x0) {
      iVar10 = FUN_6f66a400(*(undefined4 *)(iVar10 + 0x1c),in_EDX + 1,in_EDX + 2);
    }
    else {
      iVar10 = FUN_6f66a560(*(undefined4 *)(iVar10 + 0x1c),piVar2);
    }
    in_EDX[iVar5 * 9 + 0x12] = iVar10;
    in_EDX[iVar5 * 9 + 0x13] = local_20;
    iVar10 = FUN_6f272c60(in_ECX);
    in_EDX[iVar5 * 9 + 0x14] = iVar10;
    in_EDX[iVar5 * 9 + 0x15] = iVar6;
  }
  return 1;
}

