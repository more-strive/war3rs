
void FUN_6f38d5d0(uint param_1,int param_2)

{
  uint uVar1;
  uint uVar2;
  int iVar3;
  undefined4 uVar4;
  int iVar5;
  int iVar6;
  int in_ECX;
  uint uVar7;
  uint uVar8;
  uint uVar9;
  undefined4 *puVar10;
  int local_2c;
  uint local_28;
  undefined4 local_10;
  int local_c;
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  if (param_1 == 0) goto LAB_6f38d783;
  FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
  iVar3 = FUN_6f272600();
  if (iVar3 == 0) {
    local_28 = 0;
LAB_6f38d637:
    local_2c = 0;
  }
  else {
    local_28 = *(uint *)(iVar3 + 0x10);
    iVar3 = FUN_6f272910(0);
    if (iVar3 == 0) goto LAB_6f38d637;
    local_2c = FUN_6f66ea60(1);
  }
  for (iVar3 = *(int *)(in_ECX + 0x16c); 0 < iVar3; iVar3 = *(int *)(iVar3 + 4)) {
    if (*(uint *)(iVar3 + 0x5c0) != 0) {
      uVar1 = *(uint *)(iVar3 + 0x2c);
      uVar7 = *(uint *)(iVar3 + 0x5d0);
      iVar6 = *(int *)(iVar3 + 0x5d4);
      if ((uVar7 != 0) && (local_2c != 0)) {
        uVar7 = (uint)(*(uint *)(iVar3 + 0x5c4) != 0);
      }
      uVar8 = param_1;
      uVar2 = *(uint *)(iVar3 + 0x5c0);
      if (iVar6 != 0) {
        uVar8 = local_28;
        uVar2 = *(uint *)(iVar3 + 0x5c4);
      }
      uVar9 = uVar8;
      if (((uVar1 & 0x4000000) != 0) && (iVar6 != 0)) {
        uVar9 = 1;
      }
      if (uVar7 == 0) {
        if ((iVar6 == 0) || ((uVar1 & 0x400000) == 0)) {
          if (uVar2 < uVar9) goto LAB_6f38d75e;
          goto LAB_6f38d6ee;
        }
LAB_6f38d6f4:
        local_10 = *(undefined4 *)(iVar3 + 0x20);
        local_c = *(int *)(iVar3 + 0x24) + 1;
        puVar10 = &local_10;
        uVar4 = FUN_6f17a760(puVar10);
        iVar5 = FUN_6f3a7cb0(uVar4,puVar10);
        if (iVar5 != 0) {
          if (iVar6 == 0) {
            iVar6 = *(int *)(iVar5 + 0x5c0);
          }
          else {
            iVar6 = *(int *)(iVar5 + 0x5c4);
          }
          if (uVar8 <= iVar6 + uVar2) goto LAB_6f38d73a;
        }
      }
      else {
LAB_6f38d6ee:
        if ((uVar1 & 0x400000) != 0) goto LAB_6f38d6f4;
LAB_6f38d73a:
        if ((((uVar1 & 0x8000000) == 0) || (param_1 < 2)) &&
           (((uVar1 & 0x10000000) == 0 || (param_2 != 0)))) {
          FUN_6f38ccb0(iVar3 + 0x1c);
        }
      }
    }
LAB_6f38d75e:
    if (iVar3 == 0) {
      iVar3 = in_ECX + 0x168;
    }
    else {
      iVar3 = *(int *)(in_ECX + 0x164) + iVar3;
    }
  }
LAB_6f38d783:
  FUN_6f771125();
  return;
}

